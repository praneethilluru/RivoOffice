// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! On Windows, gives rivooffice-updater.exe its version (the 詳細 tab of the
//! file's properties), as rivooffice.exe's (rivo-office-app/windows/resource.rs).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../rivo-office-app/windows/resource.rs");
    #[cfg(windows)]
    {
        let target = |name: &str| std::env::var(name).unwrap_or_default();
        if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
            let mut res = Vec::new();
            // An empty resource first marks the file as 32-bit.
            push_resource(&mut res, 0, 0, &[]);
            push_version_resource(&mut res, &windows_version(), "RivoOffice Updater", "rivooffice-updater.exe");
            // Declare `asInvoker` so Windows UAC Installer Detection does not reject `*Updater.exe` with os error 740 (#433).
            push_as_invoker_manifest_resource(&mut res, "rivo.rivooffice-updater", "RivoOffice Updater");
            let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("version.res");
            std::fs::write(&out, res).unwrap();
            println!("cargo:rustc-link-arg-bin=rivooffice-updater={}", out.display());
            // Keep our embedded RT_MANIFEST as the sole manifest in the binary.
            println!("cargo:rustc-link-arg-bin=rivooffice-updater=/MANIFEST:NO");
        }
    }
}

#[cfg(windows)]
include!("../rivo-office-app/windows/resource.rs");
