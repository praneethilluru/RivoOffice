// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! GitHub issue #374 T11 (design: `tasks/doc/test-design/issue-374.md`), the entry I4: `RivoOffice --export pdf` of a docx, xlsx and pptx broken as V01, V09 and V13 ends with success
//! (the PDF written) or a failure with a reason, in 30 seconds, never a panic or an abort.

#[path = "../../rivo-ooxml/tests/zip_cases/mod.rs"]
mod zip_cases;
#[path = "../../rivo-formats/tests/dicom_cases/mod.rs"]
mod dicom_cases;
mod first_start;

use std::path::Path;
use std::process::Command;

#[test]
fn issue374_t11_cli_export_of_a_broken_zip() {
    first_start::warm(env!("CARGO_BIN_EXE_rivooffice"), "-V");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/issue374-cli");
    let mut wrong = Vec::new();
    for (ext, kind) in [("docx", rivo_formats::Kind::Document), ("xlsx", rivo_formats::Kind::Workbook), ("pptx", rivo_formats::Kind::Presentation)] {
        let good = rivo_formats::blank_file(kind).unwrap();
        for (i, (case, z)) in zip_cases::broken(&good).into_iter().filter(|(n, _)| ["V01", "V09", "V13"].iter().any(|w| n.starts_with(w))).enumerate() {
            let out = dir.join(format!("{ext}-{i}"));
            let _ = std::fs::remove_dir_all(&out);
            std::fs::create_dir_all(&out).unwrap();
            let file = out.join(format!("broken.{ext}"));
            std::fs::write(&file, &z).unwrap();
            let Some((code, _, err)) = dicom_cases::run_within(Command::new(env!("CARGO_BIN_EXE_rivooffice")).args(["--export", "pdf", "--out-dir"]).arg(&out).arg(&file), 30) else {
                wrong.push(format!("{ext} {case}: no end in 30 s"));
                continue;
            };
            match code {
                None => wrong.push(format!("{ext} {case}: ended by a signal or an abort")),
                Some(0) => {
                    if !std::fs::read_dir(&out).unwrap().flatten().any(|e| e.path().extension().is_some_and(|x| x == "pdf")) {
                        wrong.push(format!("{ext} {case}: success without a PDF"));
                    }
                }
                Some(c) if err.contains("panicked") || err.trim().is_empty() => wrong.push(format!("{ext} {case}: exit {c}, {err}")),
                Some(_) => {}
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
