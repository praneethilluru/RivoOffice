// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Counting words and characters of a text (Word's 文字カウント): what the document's count panel and the workbook's
//! word-count panel both use. The rule lives in `rivo_doc_model::word_count`, where the `NUMWORDS` field counts by it too (#295).
pub use rivo_doc_model::word_count::*;
