// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Print every worksheet cell's display text as RivoOffice reads it, for the
//! coverage tests (scripts/coverage/compare.py compares it with Excel's):
//!
//!   cargo run --release -p rivo-formats --example cell_text -- <file.xlsx>
//!
//! One line per cell: `sheet  A1  text`, with backslash, tab, CR and LF
//! written as \\, \t, \r, \n.

use rivo_doc_model::{ShapeKind, cell_name};

fn main() {
    let path = std::env::args().nth(1).expect("usage: cell_text <file.xlsx>");
    let data = std::fs::read(&path).expect("readable file");
    let p = rivo_formats::read_xlsx(&data).expect("a workbook");
    for slide in &p.slides {
        let name = slide.name.clone().unwrap_or_default();
        for shape in &slide.shapes {
            let ShapeKind::Sheet(sheet) = &shape.kind else { continue };
            for c in &sheet.cells {
                let text = c.text.replace('\\', "\\\\").replace('\t', "\\t").replace('\r', "\\r").replace('\n', "\\n");
                println!("{name}\t{}\t{text}", cell_name(c.column, c.row));
            }
        }
    }
}
