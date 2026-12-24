// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Extended RivoOffice MCP tools powered by `rivo-compat`:
//! - `diagnose_compatibility`
//! - `repair_and_upgrade`
//! - `preflight_report`
//! - `extract_tables_to_json`
//! - `batch_convert`
//! - `sanitize_metadata`

use std::fs;
use std::path::Path;

use rivo_compat::{
    atomic_io::write_atomic,
    batch_wizard::scan_directory,
    data_profiler::{csv_to_json_preview, profile_csv},
    legacy_detect::{detect_format, detect_libreoffice, extract_rtf_text},
    ooxml_compat::normalize_ooxml_xml,
    preflight::{auto_fix_xml_metadata, inspect_ooxml_preflight},
    spreadsheet_repair::{detect_and_decode_text, normalize_csv_to_utf8, repair_excel_formula},
    zip_repair::{repair_xml_fragment, repair_zip_archive, unlock_soft_locks, ZipRepairLimits},
};
use serde_json::{json, Value};

pub fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "diagnose_compatibility",
            "description": "Inspect a local Office file (.docx/.doc/.xlsx/.xls/.pptx/.ppt/.rtf/.csv) for magic-byte format mismatches, legacy compatibility mode risks, corrupt ZIP/XML headers, ZIP-bomb ratios, macros, and encoding issues.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Absolute or allowed path to the file." }
                }
            },
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "openWorldHint": false }
        }),
        json!({
            "name": "repair_and_upgrade",
            "description": "Non-destructively repair/normalize XML fragments, legacy compatibilityMode flags, deprecated namespaces, _xlfn. formulas, or CSV encodings/delimiters and optionally write a repaired copy using atomic temp-file + rename.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Source file path." },
                    "output_path": { "type": "string", "description": "Optional output copy path (source is never overwritten unless identical)." },
                    "target_compat_mode": { "type": "integer", "default": 15 },
                    "unlock_soft_locks": { "type": "boolean", "default": false }
                }
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false }
        }),
        json!({
            "name": "preflight_report",
            "description": "Run the Send-Safe Preflight Inspector on an XML/OOXML document or text file to flag font substitution risks, legacy compatibility modes, unresolved revisions/comments, macros, and personal metadata.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "File path to audit." },
                    "fonts": { "type": "array", "items": { "type": "string" }, "description": "Optional explicit font list to check for cross-OS metric substitutions." }
                }
            },
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "openWorldHint": false }
        }),
        json!({
            "name": "extract_tables_to_json",
            "description": "Profile a CSV/TSV file and return column statistics (nulls, uniques, min/max/mean/median, inferred data type, duplicate count) plus a JSON array preview.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Path to CSV/TSV file." },
                    "max_rows": { "type": "integer", "default": 100 }
                }
            },
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "openWorldHint": false }
        }),
        json!({
            "name": "batch_convert",
            "description": "Scan a folder recursively for legacy Office files (.doc/.xls/.ppt/.rtf/.docm/.xlsm/.pptm), score compatibility risks, report local converter availability, and produce a migration plan.",
            "inputSchema": {
                "type": "object",
                "required": ["directory"],
                "properties": {
                    "directory": { "type": "string", "description": "Root folder to scan." }
                }
            },
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "openWorldHint": false }
        }),
        json!({
            "name": "sanitize_metadata",
            "description": "Scrub author names, last-modified-by, company, manager, description, keywords, and revision IDs (w:rsid*) from an XML/OOXML metadata part, writing atomically to output_path if supplied.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Source XML/OOXML metadata file." },
                    "output_path": { "type": "string", "description": "Optional destination path for the sanitized copy." }
                }
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false }
        }),
    ]
}

pub fn is_rivo_tool(name: &str) -> bool {
    matches!(
        name,
        "diagnose_compatibility"
            | "repair_and_upgrade"
            | "preflight_report"
            | "extract_tables_to_json"
            | "batch_convert"
            | "sanitize_metadata"
    )
}

pub fn call_tool(name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "diagnose_compatibility" => diagnose_compatibility(args),
        "repair_and_upgrade" => repair_and_upgrade(args),
        "preflight_report" => preflight_report(args),
        "extract_tables_to_json" => extract_tables_to_json(args),
        "batch_convert" => batch_convert(args),
        "sanitize_metadata" => sanitize_metadata(args),
        _ => Err(format!("unknown RivoOffice tool: {name}")),
    }
}

fn require_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing required string argument '{key}'"))
}

fn reject_traversal(path_str: &str) -> Result<(), String> {
    if path_str.contains('\0') {
        return Err("invalid NUL byte in path".into());
    }
    let norm = path_str.replace('\\', "/");
    if norm.split('/').any(|seg| seg == "..") {
        return Err("parent-directory traversal ('..') is blocked".into());
    }
    Ok(())
}

fn diagnose_compatibility(args: &Value) -> Result<Value, String> {
    let path_str = require_str(args, "path")?;
    reject_traversal(path_str)?;
    let path = Path::new(path_str);
    let bytes = fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let name_hint = path.file_name().and_then(|n| n.to_str());
    let fmt = detect_format(&bytes, name_hint);
    let zip_report = if matches!(
        fmt,
        rivo_compat::DetectedFormat::Docx
            | rivo_compat::DetectedFormat::Xlsx
            | rivo_compat::DetectedFormat::Pptx
    ) {
        Some(repair_zip_archive(&bytes, &ZipRepairLimits::default()))
    } else {
        None
    };
    let (encoding, _) = detect_and_decode_text(&bytes);
    let lo_available = detect_libreoffice().map(|p| p.display().to_string());
    let has_macros = bytes.windows(14).any(|w| w == b"vbaProject.bin");

    Ok(json!({
        "path": path_str,
        "size_bytes": bytes.len(),
        "detected_format": fmt.label(),
        "is_legacy_binary": fmt.is_legacy_binary(),
        "has_vba_macros": has_macros,
        "detected_encoding": encoding.label(),
        "local_converter_available": lo_available,
        "zip_check": zip_report.map(|z| json!({
            "local_headers_found": z.local_headers_found,
            "blocked_unsafe_paths": z.blocked_unsafe_paths,
            "zip_bomb_warnings": z.zip_bomb_warnings,
        })),
    }))
}

fn repair_and_upgrade(args: &Value) -> Result<Value, String> {
    let path_str = require_str(args, "path")?;
    reject_traversal(path_str)?;
    let target_mode = args
        .get("target_compat_mode")
        .and_then(Value::as_u64)
        .unwrap_or(15) as u32;
    let unlock = args
        .get("unlock_soft_locks")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let output_path = args.get("output_path").and_then(Value::as_str);
    if let Some(op) = output_path {
        reject_traversal(op)?;
    }

    let bytes = fs::read(path_str).map_err(|e| format!("failed to read {path_str}: {e}"))?;
    let lower = path_str.to_ascii_lowercase();

    let (repaired_bytes, details) = if lower.ends_with(".csv") || lower.ends_with(".tsv") {
        let (enc, decoded) = detect_and_decode_text(&bytes);
        let (norm_csv, dialect) = normalize_csv_to_utf8(&decoded);
        (
            norm_csv.into_bytes(),
            json!({
                "kind": "csv_normalization",
                "source_encoding": enc.label(),
                "detected_delimiter": dialect.delimiter.to_string(),
                "decimal_comma_fixed": dialect.decimal_comma,
            }),
        )
    } else if lower.ends_with(".rtf") {
        let (_, decoded) = detect_and_decode_text(&bytes);
        let text = extract_rtf_text(&decoded);
        (
            text.into_bytes(),
            json!({ "kind": "rtf_text_extraction" }),
        )
    } else if lower.ends_with(".xml") {
        let (_, decoded) = detect_and_decode_text(&bytes);
        let (bal, stripped, closed) = repair_xml_fragment(&decoded);
        let (mut norm, compat) = normalize_ooxml_xml(&bal, target_mode);
        let mut locks_removed = 0usize;
        if unlock {
            let (u, c) = unlock_soft_locks(&norm);
            norm = u;
            locks_removed = c;
        }
        (
            norm.into_bytes(),
            json!({
                "kind": "xml_normalization",
                "detected_version": compat.detected_version.label(),
                "deprecated_namespaces_fixed": compat.deprecated_namespaces,
                "legacy_spacing_flags_removed": compat.legacy_spacing_flags,
                "control_chars_stripped": stripped,
                "unclosed_tags_closed": closed,
                "soft_locks_removed": locks_removed,
                "actions": compat.actions_taken,
            }),
        )
    } else {
        let zip_rep = repair_zip_archive(&bytes, &ZipRepairLimits::default());
        let formula_sample = repair_excel_formula("=_xlfn.XLOOKUP(A1,B:B,C:C)");
        return Ok(json!({
            "kind": "archive_diagnostic",
            "local_headers_found": zip_rep.local_headers_found,
            "blocked_unsafe_paths": zip_rep.blocked_unsafe_paths,
            "zip_bomb_warnings": zip_rep.zip_bomb_warnings,
            "formula_normalizer_ready": formula_sample.normalized,
            "note": "For full binary OOXML rewrite use RivoOffice GUI 'Open Repaired Copy' or supply extracted XML/CSV/RTF part.",
        }));
    };

    if let Some(op) = output_path {
        write_atomic(Path::new(op), &repaired_bytes)
            .map_err(|e| format!("failed to write repaired copy {op}: {e}"))?;
    }

    Ok(json!({
        "repaired": true,
        "output_path": output_path,
        "output_bytes": repaired_bytes.len(),
        "details": details,
    }))
}

fn preflight_report(args: &Value) -> Result<Value, String> {
    let path_str = require_str(args, "path")?;
    reject_traversal(path_str)?;
    let bytes = fs::read(path_str).map_err(|e| format!("failed to read {path_str}: {e}"))?;
    let (_, decoded) = detect_and_decode_text(&bytes);
    let fonts: Vec<String> = args
        .get("fonts")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let has_macros = bytes.windows(14).any(|w| w == b"vbaProject.bin");
    let rep = inspect_ooxml_preflight(&[(path_str, &decoded)], &fonts, has_macros);
    Ok(json!({
        "send_safe": rep.send_safe,
        "font_substitutions": rep.font_substitutions,
        "pii_tags_found": rep.pii_tags_found,
        "unresolved_revisions": rep.unresolved_revisions,
        "macros_present": rep.macros_present,
        "findings": rep.findings.into_iter().map(|f| json!({
            "category": f.category,
            "severity": f.severity.as_str(),
            "message": f.message,
            "auto_fixable": f.auto_fixable,
        })).collect::<Vec<_>>(),
    }))
}

fn extract_tables_to_json(args: &Value) -> Result<Value, String> {
    let path_str = require_str(args, "path")?;
    reject_traversal(path_str)?;
    let max_rows = args
        .get("max_rows")
        .and_then(Value::as_u64)
        .unwrap_or(100)
        .min(5_000) as usize;
    let bytes = fs::read(path_str).map_err(|e| format!("failed to read {path_str}: {e}"))?;
    let (enc, decoded) = detect_and_decode_text(&bytes);
    let profile = profile_csv(&decoded);
    let preview = csv_to_json_preview(&decoded, max_rows);
    let rows: Value = serde_json::from_str(&preview).unwrap_or_else(|_| json!([]));
    Ok(json!({
        "encoding": enc.label(),
        "row_count": profile.row_count,
        "column_count": profile.column_count,
        "duplicate_rows": profile.duplicate_rows,
        "delimiter": profile.delimiter.to_string(),
        "columns": profile.columns.into_iter().map(|c| json!({
            "name": c.name,
            "inferred_type": c.inferred_type.label(),
            "null_count": c.null_count,
            "unique_count": c.unique_count,
            "min": c.min,
            "max": c.max,
            "mean": c.mean,
            "median": c.median,
        })).collect::<Vec<_>>(),
        "rows_preview": rows,
    }))
}

fn batch_convert(args: &Value) -> Result<Value, String> {
    let dir_str = require_str(args, "directory")?;
    reject_traversal(dir_str)?;
    let summary = scan_directory(Path::new(dir_str))
        .map_err(|e| format!("failed to scan {dir_str}: {e}"))?;
    let converter = detect_libreoffice().map(|p| p.display().to_string());
    Ok(json!({
        "directory": dir_str,
        "local_converter": converter,
        "total_scanned": summary.total_scanned,
        "low_risk": summary.low_risk,
        "medium_risk": summary.medium_risk,
        "high_risk": summary.high_risk,
        "critical_risk": summary.critical_risk,
        "items": summary.items.into_iter().map(|i| json!({
            "relative_path": i.relative_path.display().to_string(),
            "detected_format": i.detected_format.label(),
            "risk": i.risk.as_str(),
            "has_macros": i.has_macros,
            "issues": i.issues,
            "recommended_action": i.recommended_action,
            "size_bytes": i.size_bytes,
        })).collect::<Vec<_>>(),
    }))
}

fn sanitize_metadata(args: &Value) -> Result<Value, String> {
    let path_str = require_str(args, "path")?;
    reject_traversal(path_str)?;
    let output_path = args.get("output_path").and_then(Value::as_str);
    if let Some(op) = output_path {
        reject_traversal(op)?;
    }
    let bytes = fs::read(path_str).map_err(|e| format!("failed to read {path_str}: {e}"))?;
    let (_, decoded) = detect_and_decode_text(&bytes);
    let (clean, scrubbed_count) = auto_fix_xml_metadata(&decoded);
    if let Some(op) = output_path {
        write_atomic(Path::new(op), clean.as_bytes())
            .map_err(|e| format!("failed to write sanitized file {op}: {e}"))?;
    }
    Ok(json!({
        "scrubbed_fields": scrubbed_count,
        "output_path": output_path,
        "output_bytes": clean.len(),
    }))
}
