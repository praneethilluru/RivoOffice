// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The zip readers cannot be made to expand an archive beyond 20 times its size (64 MiB at least) (#340, the low layer): neither by opening it nor by reading an entry.
use rivo_ooxml::zip::{EntryMeta, Writer};

/// An archive of one entry of `bytes` spaces (a few tens of kilobytes deflated).
fn zip_of(bytes: usize) -> Vec<u8> {
    let mut zip = Writer::new();
    zip.add("word/document.xml", EntryMeta::default(), &vec![b' '; bytes]).unwrap();
    zip.finish().unwrap()
}

#[test]
fn an_archive_that_expands_far_beyond_its_size_is_not_opened_by_either_reader() {
    let data = zip_of(200 * 1024 * 1024);
    assert!(data.len() < 1 << 20);
    let error = rivo_formats::zip::Archive::new(&data).err().expect("refused").to_string();
    assert!(error.contains("展開すると"), "{error}");
    let error = rivo_ooxml::zip::Archive::new(data.into()).err().expect("refused").to_string();
    assert!(error.contains("展開すると"), "{error}");
}

#[test]
fn an_archive_within_the_limit_is_read_whole() {
    let data = zip_of(10 * 1024 * 1024);
    let archive = rivo_formats::zip::Archive::new(&data).expect("opens");
    assert_eq!(archive.read("word/document.xml").unwrap().map(|b| b.len()), Some(10 * 1024 * 1024));
    let archive = rivo_ooxml::zip::Archive::new(data.into()).expect("opens");
    let entry = archive.entries()[0].clone();
    assert_eq!(archive.read(&entry).unwrap().len(), 10 * 1024 * 1024);
}

#[test]
fn the_limit_is_twenty_times_the_file_with_a_floor() {
    assert_eq!(rivo_ooxml::zip::expansion_limit(1000), 64 * 1024 * 1024, "the floor");
    assert_eq!(rivo_ooxml::zip::expansion_limit(100 * 1024 * 1024), 20 * 100 * 1024 * 1024);
}
