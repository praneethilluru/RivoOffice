// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! #292 T72, T74: the public `.vsdx` files collected for the diagram window (`test/corpus/vsdx/files`, 200 of them: Visio's and other makers') are read by the viewer's reading without
//! a panic, and none of them is taken for a diagram RivoOffice wrote (`diagram::from_vsdx` refuses each: they are shown, not edited). The files are not in a plain checkout: the test
//! does nothing where the folder is not (the collection is `work/corpus/vsdx/sources.tsv`'s).

use std::path::{Path, PathBuf};

fn corpus() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    [root.join("test/corpus/vsdx/files"), root.join("work/corpus/vsdx/files"), root.join("../RivoOffice/test/corpus/vsdx/files"), root.join("../RivoOffice/work/corpus/vsdx/files")].into_iter().find(|p| p.is_dir())
}

#[test]
fn the_corpus_is_read_without_a_panic_and_is_not_taken_for_rivooffices_own() {
    let Some(dir) = corpus() else {
        eprintln!("no corpus of .vsdx files here: nothing to read");
        return;
    };
    let (mut files, mut opened, mut pages) = (0usize, 0usize, 0usize);
    for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("vsdx")) {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        files += 1;
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // Reading: Ok or an error, never a panic (a panic fails the test with the name).
        let read = std::panic::catch_unwind(|| rivo_vsdx::VsdxContainer::from_bytes(bytes.clone().into()).map(|c| c.page_infos().len()));
        match read {
            Ok(Ok(n)) => {
                opened += 1;
                pages += n;
            }
            Ok(Err(_)) => {}
            Err(_) => panic!("{name}: reading it panicked"),
        }
        let editable = std::panic::catch_unwind(|| rivo_vsdx::diagram::from_vsdx(&bytes).is_ok());
        assert!(matches!(editable, Ok(false)), "{name}: a file RivoOffice did not write is not a diagram of its own (or reading it panicked)");
    }
    eprintln!("{files} files, {opened} opened, {pages} pages");
    assert!(files == 0 || opened * 10 >= files * 8, "most of the corpus opens: {opened} of {files}");
}
