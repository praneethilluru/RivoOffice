// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Print the records of an old presentation (.ppt): `cargo run --release -p rivo-formats --example ppt_dump -- <file.ppt>`.

fn main() {
    let path = std::env::args().nth(1).expect("usage: ppt_dump <file.ppt>");
    let data = std::fs::read(&path).expect("readable file");
    match rivo_formats::ppt_dump(&data) {
        Ok(text) => print!("{text}"),
        Err(e) => eprintln!("{e}"),
    }
}
