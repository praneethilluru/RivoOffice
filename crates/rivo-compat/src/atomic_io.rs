// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Hardened atomic file I/O and path-traversal protection.

use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum IoError {
    PathTraversal(String),
    Io(std::io::Error),
    ReadOnly(PathBuf),
}

impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PathTraversal(p) => write!(f, "Path traversal blocked: {p}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::ReadOnly(p) => write!(f, "File is read-only or locked: {}", p.display()),
        }
    }
}

impl std::error::Error for IoError {}

impl From<std::io::Error> for IoError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Safely joins an untrusted relative path (e.g., from a ZIP entry or MCP request)
/// onto `base_dir`, rejecting absolute paths, drive prefixes, and `..` escapes.
pub fn safe_join(base_dir: &Path, untrusted_rel: &str) -> Result<PathBuf, IoError> {
    if untrusted_rel.is_empty() || untrusted_rel.contains('\0') {
        return Err(IoError::PathTraversal(untrusted_rel.to_string()));
    }
    // Reject Windows drive letters like "C:" or UNC prefixes even on Unix.
    let normalized = untrusted_rel.replace('\\', "/");
    if normalized.starts_with('/')
        || (normalized.len() >= 2 && normalized.as_bytes()[1] == b':' && normalized.as_bytes()[0].is_ascii_alphabetic())
    {
        return Err(IoError::PathTraversal(untrusted_rel.to_string()));
    }
    let mut out = base_dir.to_path_buf();
    for comp in Path::new(&normalized).components() {
        match comp {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(IoError::PathTraversal(untrusted_rel.to_string()));
            }
        }
    }
    Ok(out)
}

/// Writes `bytes` to `target` atomically using a sibling temporary file + `sync_all` + rename.
/// Never leaves a truncated or corrupted destination file on crash or partial write.
pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), IoError> {
    if target.exists() {
        let meta = fs::metadata(target)?;
        if meta.permissions().readonly() {
            return Err(IoError::ReadOnly(target.to_path_buf()));
        }
    }
    let parent = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    let stem = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("rivo");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let tmp_path = parent.join(format!(".{stem}.{pid}.{nanos}.rivo.tmp"));

    let write_res = (|| -> Result<(), std::io::Error> {
        let mut f = File::create(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp_path, target)?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(IoError::Io(e));
    }
    Ok(())
}

/// Checks if a relative archive member name is safe (no traversal, absolute root, or NUL).
pub fn is_safe_archive_entry(name: &str) -> bool {
    if name.is_empty() || name.contains('\0') {
        return false;
    }
    let norm = name.replace('\\', "/");
    if norm.starts_with('/') || (norm.len() >= 2 && norm.as_bytes()[1] == b':') {
        return false;
    }
    !norm.split('/').any(|seg| seg == "..")
}

/// Fast deterministic FNV-1a 64-bit checksum (no external crate required).
pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
