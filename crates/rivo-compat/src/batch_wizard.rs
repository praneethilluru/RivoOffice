// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Batch Legacy Migration Wizard: recursively scans folders, scores compatibility
//! risks, preserves relative directory structure, and reports conversion actions.

use std::fs;
use std::path::{Path, PathBuf};

use crate::legacy_detect::{detect_format, DetectedFormat};
use crate::zip_repair::{repair_zip_archive, ZipRepairLimits};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl RiskLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BatchItemReport {
    pub relative_path: PathBuf,
    pub detected_format: DetectedFormat,
    pub risk: RiskLevel,
    pub has_macros: bool,
    pub issues: Vec<String>,
    pub recommended_action: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct BatchMigrationSummary {
    pub total_scanned: usize,
    pub low_risk: usize,
    pub medium_risk: usize,
    pub high_risk: usize,
    pub critical_risk: usize,
    pub items: Vec<BatchItemReport>,
}

const OFFICE_EXTS: &[&str] = &[
    "doc", "docx", "docm", "dot", "dotx", "rtf",
    "xls", "xlsx", "xlsm", "xlsb", "xlt", "xltx", "csv", "tsv",
    "ppt", "pptx", "pptm", "pps", "ppsx", "pot", "potx",
    "odt", "ods", "odp",
];

/// Recursively scans `dir` and produces a compatibility risk assessment for every Office file.
pub fn scan_directory(dir: &Path) -> Result<BatchMigrationSummary, std::io::Error> {
    let mut summary = BatchMigrationSummary::default();
    walk(dir, dir, &mut summary)?;
    Ok(summary)
}

fn walk(root: &Path, cur: &Path, summary: &mut BatchMigrationSummary) -> Result<(), std::io::Error> {
    for entry in fs::read_dir(cur)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk(root, &path, summary)?;
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if !OFFICE_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        let meta = entry.metadata()?;
        let bytes = fs::read(&path)?;
        let fmt = detect_format(&bytes, path.file_name().and_then(|n| n.to_str()));
        let has_macros = matches!(ext.as_str(), "docm" | "xlsm" | "pptm")
            || bytes.windows(14).any(|w| w == b"vbaProject.bin");

        let mut issues = Vec::new();
        let mut risk = RiskLevel::Low;

        if matches!(
            fmt,
            DetectedFormat::LegacyDoc { extension_mismatch: true }
                | DetectedFormat::LegacyXls { extension_mismatch: true }
                | DetectedFormat::LegacyPpt { extension_mismatch: true }
        ) {
            issues.push("Extension mismatch: legacy OLE2 binary renamed to modern OOXML extension".to_string());
            risk = risk.max(RiskLevel::Critical);
        } else if fmt.is_legacy_binary() {
            issues.push(format!("Legacy binary format detected: {}", fmt.label()));
            risk = risk.max(RiskLevel::High);
        }

        if fmt == DetectedFormat::EncryptedOffice {
            issues.push("Password-protected/encrypted container requires user credentials".to_string());
            risk = risk.max(RiskLevel::Medium);
        }

        if has_macros {
            issues.push("Contains VBA macro payload (vbaProject.bin)".to_string());
            risk = risk.max(RiskLevel::High);
        }

        if matches!(fmt, DetectedFormat::Docx | DetectedFormat::Xlsx | DetectedFormat::Pptx) {
            let zip_rep = repair_zip_archive(&bytes, &ZipRepairLimits::default());
            if !zip_rep.blocked_unsafe_paths.is_empty() {
                issues.push(format!(
                    "Archive contains {} unsafe path entry(ies)",
                    zip_rep.blocked_unsafe_paths.len()
                ));
                risk = risk.max(RiskLevel::Critical);
            }
            if !zip_rep.zip_bomb_warnings.is_empty() {
                issues.push(format!(
                    "Archive triggered {} decompression safety warning(s)",
                    zip_rep.zip_bomb_warnings.len()
                ));
                risk = risk.max(RiskLevel::Critical);
            }
            if zip_rep.local_headers_found == 0 {
                issues.push("Corrupt or unreadable OOXML archive".to_string());
                risk = risk.max(RiskLevel::Critical);
            }
        }

        let action = match (&fmt, risk) {
            (_, RiskLevel::Critical) => "Quarantine & run Rivo Repair & Normalize".to_string(),
            (DetectedFormat::LegacyDoc { .. }, _) => "Convert to modern .docx".to_string(),
            (DetectedFormat::LegacyXls { .. }, _) => "Convert to modern .xlsx".to_string(),
            (DetectedFormat::LegacyPpt { .. }, _) => "Convert to modern .pptx".to_string(),
            (DetectedFormat::Rtf, _) => "Import & upgrade to .docx".to_string(),
            (_, RiskLevel::High) => "Audit macros & normalize OOXML parts".to_string(),
            (_, RiskLevel::Medium) => "Inspect before sharing".to_string(),
            _ => "Ready (modern format)".to_string(),
        };

        summary.total_scanned += 1;
        match risk {
            RiskLevel::Low => summary.low_risk += 1,
            RiskLevel::Medium => summary.medium_risk += 1,
            RiskLevel::High => summary.high_risk += 1,
            RiskLevel::Critical => summary.critical_risk += 1,
        }
        summary.items.push(BatchItemReport {
            relative_path: rel,
            detected_format: fmt,
            risk,
            has_macros,
            issues,
            recommended_action: action,
            size_bytes: meta.len(),
        });
    }
    Ok(())
}
