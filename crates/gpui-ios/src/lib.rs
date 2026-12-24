// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy and masanork (contributed under the RivoOffice CLA, https://github.com/praneethilluru/RivoOffice/issues/247)
//! iOS platform backend of GPUI (platform modules are iOS-only so that the workspace checks everywhere).
pub mod appearance;
pub mod tab_key;

#[cfg(target_os = "ios")]
mod bridge;
#[cfg(target_os = "ios")]
mod dispatcher;
#[cfg(target_os = "ios")]
mod display;
#[cfg(target_os = "ios")]
mod platform;
#[cfg(target_os = "ios")]
mod window;

#[cfg(target_os = "ios")]
pub use bridge::{KeyboardInfo, KeyboardKind, hide_keyboard, set_keyboard_type, keyboard, make_non_null_view, set_edge_colors, sync_saved_file, has_original, refresh_from_original, release_working_copy, pick_photo_for_open, pick_image_file_for_open};
#[cfg(target_os = "ios")]
pub use platform::{IosPlatform, headless_text_system};
