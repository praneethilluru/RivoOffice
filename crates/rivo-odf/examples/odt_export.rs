// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Writes a Word document or an OpenDocument text as an OpenDocument text: `odt_export <in.docx|in.odt> <out.odt>`.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(input), Some(output)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: odt_export <in.docx|in.odt> <out.odt>");
        std::process::exit(2);
    };
    let document = rivo_odf::read(&std::fs::read(input).expect("read")).expect("parse");
    std::fs::write(output, rivo_odf::export_docx_to_odt(&document).expect("write as OpenDocument")).expect("write");
}
