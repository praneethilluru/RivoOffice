// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Local Version Snapshots & Crash Recovery Vault using atomic temp-file writes
//! and FNV-1a 64-bit integrity checksums.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::atomic_io::{fnv1a_64, write_atomic, IoError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotEntry {
    pub id: String,
    pub doc_key: String,
    pub timestamp_secs: u64,
    pub reason: String,
    pub checksum_hex: String,
    pub size_bytes: usize,
    pub path: PathBuf,
}

#[derive(Clone, Debug)]
pub struct SnapshotVault {
    root_dir: PathBuf,
    max_per_doc: usize,
}

impl SnapshotVault {
    pub fn new(root_dir: impl Into<PathBuf>, max_per_doc: usize) -> Self {
        Self {
            root_dir: root_dir.into(),
            max_per_doc: max_per_doc.max(1),
        }
    }

    fn doc_dir(&self, doc_key: &str) -> PathBuf {
        let safe_key: String = doc_key
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .take(64)
            .collect();
        let hash = fnv1a_64(doc_key.as_bytes());
        self.root_dir.join(format!("{safe_key}-{hash:016x}"))
    }

    /// Saves a lightweight timestamped snapshot atomically before a Save or Repair operation.
    pub fn create_snapshot(&self, doc_key: &str, reason: &str, bytes: &[u8]) -> Result<SnapshotEntry, IoError> {
        let dir = self.doc_dir(doc_key);
        fs::create_dir_all(&dir)?;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let checksum = fnv1a_64(bytes);
        let id = format!("{ts}-{nanos:09}");
        let safe_reason: String = reason
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
            .take(24)
            .collect();
        let file_name = format!("{id}__{safe_reason}__{checksum:016x}.snap");
        let path = dir.join(file_name);
        write_atomic(&path, bytes)?;
        self.prune_old(&dir)?;
        Ok(SnapshotEntry {
            id,
            doc_key: doc_key.to_string(),
            timestamp_secs: ts,
            reason: reason.to_string(),
            checksum_hex: format!("{checksum:016x}"),
            size_bytes: bytes.len(),
            path,
        })
    }

    /// Lists all snapshots for `doc_key`, newest first.
    pub fn list_snapshots(&self, doc_key: &str) -> Vec<SnapshotEntry> {
        let dir = self.doc_dir(doc_key);
        let Ok(rd) = fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        for item in rd.flatten() {
            let path = item.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.ends_with(".snap") {
                continue;
            }
            let stem = name.trim_end_matches(".snap");
            let mut parts = stem.split("__");
            let id = parts.next().unwrap_or("").to_string();
            let reason = parts.next().unwrap_or("manual").replace('_', " ");
            let checksum_hex = parts.next().unwrap_or("").to_string();
            let ts = id
                .split('-')
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let size_bytes = item.metadata().map(|m| m.len() as usize).unwrap_or(0);
            entries.push(SnapshotEntry {
                id,
                doc_key: doc_key.to_string(),
                timestamp_secs: ts,
                reason,
                checksum_hex,
                size_bytes,
                path,
            });
        }
        entries.sort_by(|a, b| b.id.cmp(&a.id));
        entries
    }

    /// Restores snapshot bytes and verifies checksum integrity.
    pub fn restore_snapshot(&self, entry: &SnapshotEntry) -> Result<Vec<u8>, IoError> {
        let data = fs::read(&entry.path)?;
        let actual = format!("{:016x}", fnv1a_64(&data));
        if !entry.checksum_hex.is_empty() && actual != entry.checksum_hex {
            return Err(IoError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Snapshot integrity checksum mismatch",
            )));
        }
        Ok(data)
    }

    /// Writes a crash-recovery sentinel before an editing session.
    pub fn mark_session_active(&self, doc_key: &str) -> Result<PathBuf, IoError> {
        let dir = self.doc_dir(doc_key);
        fs::create_dir_all(&dir)?;
        let sentinel = dir.join(".active.lock");
        write_atomic(&sentinel, std::process::id().to_string().as_bytes())?;
        Ok(sentinel)
    }

    /// Clears the crash-recovery sentinel on clean exit.
    pub fn clear_session_active(&self, doc_key: &str) {
        let sentinel = self.doc_dir(doc_key).join(".active.lock");
        let _ = fs::remove_file(sentinel);
    }

    /// Returns true if an active sentinel was left behind (indicating unexpected crash).
    pub fn needs_crash_recovery(&self, doc_key: &str) -> bool {
        self.doc_dir(doc_key).join(".active.lock").exists()
    }

    fn prune_old(&self, dir: &Path) -> Result<(), IoError> {
        let Ok(rd) = fs::read_dir(dir) else {
            return Ok(());
        };
        let mut snaps: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("snap"))
            .collect();
        snaps.sort();
        while snaps.len() > self.max_per_doc {
            let oldest = snaps.remove(0);
            let _ = fs::remove_file(oldest);
        }
        Ok(())
    }
}
