// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The version the server says it is (`RIVO_VERSION`): the app's, from build-version.txt (the same as rivo-office-shell's build.rs).

use std::path::Path;

fn main() {
    app_version();
}

/// The version the app shows (`RIVO_VERSION`), the one build-version.txt (at the top of the repository: a platform, a tab and its
/// version, per line) gives the platform built for: Windows, macOS, Linux or wasm. The same as rivo-office-app's build.rs.
fn app_version() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../build-version.txt");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let target = |name: &str| std::env::var(name).unwrap_or_default();
    let platform = match (target("CARGO_CFG_TARGET_OS").as_str(), target("CARGO_CFG_TARGET_FAMILY").as_str()) {
        ("windows", _) => "Windows",
        ("macos", _) => "macOS",
        ("linux", _) => "Linux",
        ("android", _) => "Android",
        ("ios", _) => "iOS",
        (_, "wasm") => "wasm",
        (os, _) => panic!("build-version.txt has no line for {os}"),
    };
    let version = text
        .lines()
        .filter_map(|line| line.trim_end_matches('\r').split_once('\t'))
        .find(|(name, _)| name.trim() == platform)
        .map(|(_, version)| version.trim().to_string())
        .unwrap_or_else(|| panic!("build-version.txt has no {platform} line"));
    println!("cargo:rustc-env=RIVO_VERSION={version}");
}
