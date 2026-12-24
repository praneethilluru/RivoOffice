// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! rivo-office-roundtrip: open an Office file as RivoOffice does and save it
//! again, with no edit, for checking that saving does not break files.
//!
//!   rivo-office-roundtrip keep|rewrite <in.pptx|xlsx|docx> <out>
//!
//! - `keep`: the save RivoOffice does (parts with no change are written back
//!   as they were).
//! - `rewrite`: every XML part written again from the XML tree
//!   (`SaveOptions::regenerate_xml`), to check the writer on all of them.
//!
//! Exit status: 0 when saved, 2 on errors.

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [mode, input, output] = &args[..] else {
        eprintln!("使い方: rivo-office-roundtrip keep|rewrite <入力> <出力>");
        return std::process::ExitCode::from(2);
    };
    let regenerate_xml = match mode.as_str() {
        "keep" => false,
        "rewrite" => true,
        other => {
            eprintln!("rivo-office-roundtrip: keep か rewrite を指定してください: {other}");
            return std::process::ExitCode::from(2);
        }
    };
    let result = (|| -> Result<(), String> {
        let data = std::fs::read(input).map_err(|e| format!("{input}: {e}"))?;
        let opened = rivo_formats::open(data).map_err(|e| format!("{input}: {e}"))?;
        let saved = opened.source.save(&opened.presentation, rivo_formats::SaveOptions { regenerate_xml }).map_err(|e| format!("{input}: {e}"))?;
        std::fs::write(output, saved).map_err(|e| format!("{output}: {e}"))
    })();
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("rivo-office-roundtrip: {err}");
            std::process::ExitCode::from(2)
        }
    }
}
