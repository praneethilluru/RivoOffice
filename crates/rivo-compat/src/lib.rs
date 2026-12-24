// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! RivoOffice Universal Format Compatibility Engine ("Rivo Repair & Normalize").
//!
//! Pure-Rust, zero-dependency, Wasm-ready library powering:
//! - Multi-version OOXML compatibility mode normalization (Office 2003–365)
//! - Legacy binary format detection (`.doc`, `.xls`, `.ppt`, `.rtf`) & local converter bridge
//! - Cross-OS metric-compatible font substitution (Windows ↔ macOS ↔ Linux)
//! - Damaged/corrupted ZIP & XML auto-repair with ZIP-bomb & path-traversal defense
//! - Spreadsheet `_xlfn.` formula repair, encoding detection, and locale delimiter normalization
//! - Batch legacy migration wizard
//! - Cross-platform Preflight Check ("Send-Safe Inspector") & privacy metadata scrubber
//! - Atomic local version snapshots & crash-recovery vault
//! - High-speed streaming CSV/TSV data profiler
//! - Starter template gallery & export presets

pub mod atomic_io;
pub mod batch_wizard;
pub mod data_profiler;
pub mod font_map;
pub mod legacy_detect;
pub mod ooxml_compat;
pub mod preflight;
pub mod snapshots;
pub mod spreadsheet_repair;
pub mod templates;
pub mod zip_repair;

pub use atomic_io::{safe_join, write_atomic, IoError};
pub use batch_wizard::{scan_directory, BatchItemReport, BatchMigrationSummary, RiskLevel};
pub use data_profiler::{deduplicate_csv, profile_csv, ColumnProfile, DataProfile, InferredType};
pub use font_map::{substitute_font, FontSubstitutionBadge, TargetOs};
pub use legacy_detect::{detect_format, detect_libreoffice, extract_rtf_text, DetectedFormat};
pub use ooxml_compat::{
    inspect_compat_mode, normalize_ooxml_xml, CompatibilityReport, OfficeVersion,
};
pub use preflight::{
    auto_fix_xml_metadata, inspect_ooxml_preflight, PreflightFinding, PreflightReport,
    PreflightSeverity,
};
pub use snapshots::{SnapshotEntry, SnapshotVault};
pub use spreadsheet_repair::{
    detect_and_decode_text, detect_csv_dialect, normalize_csv_to_utf8, repair_excel_formula,
    CsvDialect, DetectedEncoding, FormulaRepair,
};
pub use templates::{all_templates, StarterTemplate, TemplateKind};
pub use zip_repair::{
    repair_xml_fragment, repair_zip_archive, sanitize_content_types, unlock_soft_locks,
    ZipRepairLimits, ZipRepairReport,
};
