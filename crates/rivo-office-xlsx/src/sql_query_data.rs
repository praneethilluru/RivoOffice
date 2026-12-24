// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The value of a field of a CSV file the browser version of the SQL panel reads (data, not a field of a panel: a number when the text is one, else the text).

use rivo_doc_model::CellValue;

pub(crate) fn csv_field_value(field: &str, typing: rivo_calc::input::CsvTyping) -> CellValue {
    typing.table_value(field)
}
