// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! CMYK colours in the editor (RivoOffice's own; PowerPoint has none): the converter in use and the conversions are
//! `rivo_office_base::cmyk`; what is here is what the window asks of them (a file with the CMYK mode on).

pub use rivo_office_base::cmyk::*;

use super::editor::BaseEditor;

impl BaseEditor {
    /// Whether the screen's format has the CMYK mode (a presentation) and its file has it on.
    pub(crate) fn cmyk_on(&self) -> bool {
        self.has_cmyk() && self.presentation().cmyk.enabled
    }
}
