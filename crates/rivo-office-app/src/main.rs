// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Native build of the RivoOffice presentation editor, for development.

// On Windows, a GUI app: no console window opens beside it.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(all(not(target_family = "wasm"), not(target_os = "android"), not(target_os = "ios")))]
    rivo_office_app::run_native();
}
