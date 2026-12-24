// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The drawing (`.vsdx`) format of RivoOffice (#292, the design `tasks/doc/design/292-vsdx-editor.md`). The stencil table, the placement of a stencil's shape on the page and the
//! starter templates are here (`stencil`), on the model `rivo_doc_model::diagram::Diagram`; the format's editor (the window's parts) is added to this crate.

pub mod stencil;
pub mod editor;
pub mod picture;
pub use editor::DiagramFormat;
pub use rivo_vsdx;
