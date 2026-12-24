// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The app's one limit of the size of a picture: this is the name the crates above use. The one definition (and its tests) is in `rivo_ooxml::image_limit`, a crate the readers of
//! XPS, OFD and DocuWorks and the Windows shell extension can reach too (so that no format keeps a limit of its own).
pub use rivo_ooxml::image_limit::*;
