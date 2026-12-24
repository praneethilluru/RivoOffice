// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! GitHub issues #350, #351: JSON nested without end is refused in the 2 MiB of a thread.
#[test]
fn json_nested_without_end_is_refused() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let n = 100_000;
            assert!(rivo_imgdiff::json::parse(&format!("{}1{}", "[".repeat(n), "]".repeat(n))).is_err());
            assert!(rivo_imgdiff::json::parse(&format!("{}1{}", "{\"a\":".repeat(n), "}".repeat(n))).is_err());
        })
        .unwrap()
        .join()
        .unwrap();
}
