// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy

use std::fs;
use std::path::Path;

use rivo_compat::{
    all_templates,
    atomic_io::{safe_join, write_atomic},
    batch_wizard::{scan_directory, RiskLevel},
    data_profiler::{csv_to_json_preview, deduplicate_csv, profile_csv, InferredType},
    font_map::{build_substitution_badges, substitute_font, TargetOs},
    legacy_detect::{detect_format, extract_rtf_text, DetectedFormat, OLE2_MAGIC},
    ooxml_compat::{inspect_compat_mode, normalize_ooxml_xml, OfficeVersion},
    preflight::{auto_fix_xml_metadata, inspect_ooxml_preflight},
    snapshots::SnapshotVault,
    spreadsheet_repair::{
        detect_and_decode_text, detect_csv_dialect, normalize_csv_to_utf8, repair_excel_formula,
        DetectedEncoding,
    },
    zip_repair::{
        prune_orphaned_rels, repair_xml_fragment, repair_zip_archive, sanitize_content_types,
        unlock_soft_locks, ZipRepairLimits,
    },
};

#[test]
fn ooxml_compat_upgrades_word_2007_and_2010() {
    let settings = r#"<?xml version="1.0"?><w:settings xmlns:w="http://schemas.microsoft.com/office/word/2003/wordml"><w:compat><w:useFELayout/><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="12"/></w:compat><w:documentProtection w:edit="readOnly"/></w:settings>"#;
    assert_eq!(inspect_compat_mode(settings), Some(12));
    let (normalized, report) = normalize_ooxml_xml(settings, 15);
    assert_eq!(report.detected_version, OfficeVersion::Office2007);
    assert!(report.deprecated_namespaces >= 1);
    assert!(report.legacy_spacing_flags >= 1);
    assert!(report.soft_locks_detected);
    assert_eq!(inspect_compat_mode(&normalized), Some(15));
    assert!(!normalized.contains("useFELayout"));
}

#[test]
fn detects_legacy_ole2_and_extension_mismatch() {
    let mut fake_doc = OLE2_MAGIC.to_vec();
    fake_doc.resize(64, 0);
    for b in "WordDocument".bytes() {
        fake_doc.push(b);
        fake_doc.push(0);
    }
    assert_eq!(
        detect_format(&fake_doc, Some("contract.docx")),
        DetectedFormat::LegacyDoc { extension_mismatch: true }
    );
    assert_eq!(
        detect_format(&fake_doc, Some("contract.doc")),
        DetectedFormat::LegacyDoc { extension_mismatch: false }
    );
}

#[test]
fn detects_encrypted_office_and_extracts_rtf() {
    let mut enc = OLE2_MAGIC.to_vec();
    for b in "EncryptedPackage".bytes() {
        enc.push(b);
        enc.push(0);
    }
    assert_eq!(detect_format(&enc, Some("secret.docx")), DetectedFormat::EncryptedOffice);

    let rtf = r#"{\rtf1\ansi{\fonttbl{\f0 Calibri;}}Hello\par World\tab 123\u8364?}"#;
    assert_eq!(detect_format(rtf.as_bytes(), Some("note.rtf")), DetectedFormat::Rtf);
    let text = extract_rtf_text(rtf);
    assert!(text.contains("Hello\nWorld\t123€"), "got: {text:?}");
}

#[test]
fn metric_font_substitution_maps_core_office_fonts() {
    let calibri = substitute_font("Calibri", TargetOs::Linux).unwrap();
    assert_eq!(calibri.substituted, "Carlito");
    assert!(calibri.metric_exact);

    let cambria = substitute_font("Cambria", TargetOs::MacOs).unwrap();
    assert_eq!(cambria.substituted, "Caladea");
    assert!(cambria.metric_exact);

    let aptos = substitute_font("Aptos", TargetOs::Linux).unwrap();
    assert_eq!(aptos.substituted, "Inter");

    // Same OS native font returns None
    assert!(substitute_font("Calibri", TargetOs::Windows).is_none());

    let badges = build_substitution_badges(
        &["Calibri".into(), "calibri".into(), "Arial".into()],
        TargetOs::Linux,
    );
    assert_eq!(badges.len(), 2);
}

#[test]
fn zip_repair_blocks_traversal_and_zip_bomb() {
    let mut zip = Vec::new();
    let name = b"../evil.xml";
    let comp_size: u32 = 10;
    let uncomp_size: u32 = 50_000;
    zip.extend_from_slice(b"PK\x03\x04");
    zip.extend_from_slice(&20u16.to_le_bytes()); // version
    zip.extend_from_slice(&0u16.to_le_bytes()); // flags
    zip.extend_from_slice(&8u16.to_le_bytes()); // deflate
    zip.extend_from_slice(&0u16.to_le_bytes()); // time
    zip.extend_from_slice(&0u16.to_le_bytes()); // date
    zip.extend_from_slice(&0u32.to_le_bytes()); // crc
    zip.extend_from_slice(&comp_size.to_le_bytes());
    zip.extend_from_slice(&uncomp_size.to_le_bytes());
    zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(name);
    zip.extend_from_slice(&[0u8; 10]);

    let rep = repair_zip_archive(&zip, &ZipRepairLimits::default());
    assert_eq!(rep.local_headers_found, 1);
    assert_eq!(rep.blocked_unsafe_paths, vec!["../evil.xml"]);
    assert!(!rep.zip_bomb_warnings.is_empty());
}

#[test]
fn xml_repair_balances_tags_unlocks_and_prunes_rels() {
    let broken = "<w:document><w:body><w:p>Hello\x07World";
    let (fixed, stripped, closed) = repair_xml_fragment(broken);
    assert_eq!(stripped, 1);
    assert_eq!(closed, vec!["w:p", "w:body", "w:document"]);
    assert!(fixed.ends_with("</w:p></w:body></w:document>"));

    let (ct, repaired) = sanitize_content_types("corrupt");
    assert!(repaired);
    assert!(ct.contains("<Types"));

    let locked = r#"<w:settings><w:documentProtection w:edit="readOnly"/><sheetProtection sheet="1"/></w:settings>"#;
    let (unlocked, removed) = unlock_soft_locks(locked);
    assert_eq!(removed, 2);
    assert!(!unlocked.contains("Protection"));

    let rels = r#"<Relationships><Relationship Id="rId1" Target="word/document.xml"/><Relationship Id="rId2" Target="word/missing.xml"/><Relationship Id="rId3" TargetMode="External" Target="https://example.com"/></Relationships>"#;
    let (pruned_xml, pruned_count) = prune_orphaned_rels(rels, &["word/document.xml".to_string()]);
    assert_eq!(pruned_count, 1);
    assert!(pruned_xml.contains("rId1"));
    assert!(!pruned_xml.contains("rId2"));
    assert!(pruned_xml.contains("rId3"));
}

#[test]
fn spreadsheet_repairs_xlfn_cse_encoding_and_eu_csv() {
    let f = repair_excel_formula("{=_xlfn.XLOOKUP(A1,B:B,_xlfn.TEXTJOIN(\",\",TRUE,C:C))}");
    assert!(f.had_cse_array_wrapper);
    assert_eq!(f.normalized, "=XLOOKUP(A1,B:B,TEXTJOIN(\",\",TRUE,C:C))");
    assert!(f.stripped_xlfn_functions.contains(&"XLOOKUP".to_string()));
    assert!(f.stripped_xlfn_functions.contains(&"TEXTJOIN".to_string()));

    let bom_utf8 = b"\xEF\xBB\xBFhello,world";
    let (enc, decoded) = detect_and_decode_text(bom_utf8);
    assert_eq!(enc, DetectedEncoding::Utf8Bom);
    assert_eq!(decoded, "hello,world");

    let eu = "Item;Price\nCoffee;4,50\nTea;3,25\n";
    let d = detect_csv_dialect(eu);
    assert_eq!(d.delimiter, ';');
    assert!(d.decimal_comma);
    let (norm, _) = normalize_csv_to_utf8(eu);
    assert!(norm.contains("Coffee,4.50"));
    assert!(norm.contains("Tea,3.25"));
}

#[test]
fn preflight_and_metadata_scrubber_work() {
    let core = "<cp:coreProperties><dc:creator>Jane Doe</dc:creator><cp:lastModifiedBy>Bob</cp:lastModifiedBy></cp:coreProperties>";
    let settings = r#"<w:settings><w:compat><w:compatSetting w:name="compatibilityMode" w:val="12"/></w:compat></w:settings>"#;
    let rep = inspect_ooxml_preflight(
        &[("docProps/core.xml", core), ("word/settings.xml", settings)],
        &["Calibri".into()],
        true,
    );
    assert!(!rep.send_safe);
    assert!(rep.macros_present);
    assert_eq!(rep.pii_tags_found, 2);
    assert_eq!(rep.font_substitutions, 1);

    let doc = r#"<w:p w:rsidR="00AB12CD" w:rsidRPr="00EF3456"><dc:creator>Alice</dc:creator></w:p>"#;
    let (scrubbed, count) = auto_fix_xml_metadata(doc);
    assert!(count >= 3);
    assert!(!scrubbed.contains("Alice"));
    assert!(!scrubbed.contains("w:rsidR="));
}

#[test]
fn data_profiler_dedup_and_json_preview() {
    let csv = "id,score,email,active\n1,10.5,a@x.com,true\n2,20.5,b@x.com,false\n2,20.5,b@x.com,false\n3,,c@x.com,true\n";
    let p = profile_csv(csv);
    assert_eq!(p.row_count, 4);
    assert_eq!(p.column_count, 4);
    assert_eq!(p.duplicate_rows, 1);
    assert_eq!(p.columns[0].inferred_type, InferredType::Integer);
    assert_eq!(p.columns[1].inferred_type, InferredType::Float);
    assert_eq!(p.columns[1].null_count, 1);
    assert_eq!(p.columns[2].inferred_type, InferredType::Email);
    assert_eq!(p.columns[3].inferred_type, InferredType::Boolean);
    assert!((p.columns[1].max.unwrap() - 20.5).abs() < 1e-6);

    let (deduped, removed) = deduplicate_csv(csv);
    assert_eq!(removed, 1);
    assert_eq!(deduped.lines().count(), 4); // header + 3 unique rows

    let json = csv_to_json_preview(csv, 2);
    assert!(json.contains("\"email\": \"a@x.com\""));
}

#[test]
fn snapshots_atomic_io_path_safety_and_batch_scan() {
    let base = std::env::temp_dir().join(format!("rivo_compat_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    // Path traversal blocked
    assert!(safe_join(&base, "../escape.txt").is_err());
    assert!(safe_join(&base, "/etc/passwd").is_err());
    assert!(safe_join(&base, r"C:\Windows\System32\cmd.exe").is_err());
    assert!(safe_join(&base, "sub/ok.docx").is_ok());

    // Atomic write
    let target = base.join("atomic.txt");
    write_atomic(&target, b"hello rivo").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"hello rivo");

    // Snapshot vault + crash recovery
    let vault = SnapshotVault::new(base.join("vault"), 2);
    assert!(!vault.needs_crash_recovery("doc.docx"));
    vault.mark_session_active("doc.docx").unwrap();
    assert!(vault.needs_crash_recovery("doc.docx"));
    let s1 = vault.create_snapshot("doc.docx", "before save", b"v1").unwrap();
    let _s2 = vault.create_snapshot("doc.docx", "before repair", b"v2").unwrap();
    let s3 = vault.create_snapshot("doc.docx", "final", b"v3").unwrap();
    assert_eq!(vault.restore_snapshot(&s3).unwrap(), b"v3");
    assert_eq!(vault.list_snapshots("doc.docx").len(), 2); // pruned oldest (s1)
    assert!(!s1.path.exists());
    vault.clear_session_active("doc.docx");
    assert!(!vault.needs_crash_recovery("doc.docx"));

    // Batch directory scan with renamed legacy OLE2 file
    let scan_dir = base.join("scan");
    fs::create_dir_all(&scan_dir).unwrap();
    let mut legacy = OLE2_MAGIC.to_vec();
    for b in "WordDocument".bytes() {
        legacy.push(b);
        legacy.push(0);
    }
    fs::write(scan_dir.join("renamed.docx"), &legacy).unwrap();
    fs::write(scan_dir.join("notes.csv"), b"a,b\n1,2\n").unwrap();
    let summary = scan_directory(&scan_dir).unwrap();
    assert_eq!(summary.total_scanned, 2);
    assert_eq!(summary.critical_risk, 1);
    assert!(summary.items.iter().any(|i| i.risk == RiskLevel::Critical));

    // Starter templates present
    assert!(all_templates().len() >= 4);

    let _ = fs::remove_dir_all(Path::new(&base));
}
