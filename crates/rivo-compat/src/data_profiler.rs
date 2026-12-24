// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! High-Speed Data Profiler for large CSV/TSV datasets: computes per-column
//! nulls, unique counts, min/max/mean/median, inferred data type, duplicate rows,
//! one-click duplicate removal, and JSON preview export.

use std::collections::HashSet;

use crate::spreadsheet_repair::{detect_csv_dialect, parse_delimited_line};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InferredType {
    Empty,
    Integer,
    Float,
    Boolean,
    Date,
    Email,
    Text,
}

impl InferredType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Integer => "integer",
            Self::Float => "float",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Email => "email",
            Self::Text => "text",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColumnProfile {
    pub name: String,
    pub total_rows: usize,
    pub null_count: usize,
    pub unique_count: usize,
    pub inferred_type: InferredType,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub mean: Option<f64>,
    pub median: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DataProfile {
    pub row_count: usize,
    pub column_count: usize,
    pub duplicate_rows: usize,
    pub delimiter: char,
    pub columns: Vec<ColumnProfile>,
}

struct ColAcc {
    name: String,
    nulls: usize,
    uniques: HashSet<String>,
    unique_cap_hit: bool,
    nums: Vec<f64>,
    saw_int: usize,
    saw_float: usize,
    saw_bool: usize,
    saw_date: usize,
    saw_email: usize,
    saw_text: usize,
    min: f64,
    max: f64,
    sum: f64,
    num_count: usize,
}

const MAX_UNIQUE_TRACKED: usize = 50_000;
const MAX_MEDIAN_SAMPLE: usize = 25_000;

/// Profiles a CSV/TSV string in a single linear streaming pass.
pub fn profile_csv(input: &str) -> DataProfile {
    let dialect = detect_csv_dialect(input);
    let mut lines = input.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return DataProfile {
            row_count: 0,
            column_count: 0,
            duplicate_rows: 0,
            delimiter: dialect.delimiter,
            columns: Vec::new(),
        };
    };

    let headers = parse_delimited_line(header_line, dialect.delimiter);
    let col_count = headers.len();
    let mut accs: Vec<ColAcc> = headers
        .into_iter()
        .map(|name| ColAcc {
            name,
            nulls: 0,
            uniques: HashSet::new(),
            unique_cap_hit: false,
            nums: Vec::new(),
            saw_int: 0,
            saw_float: 0,
            saw_bool: 0,
            saw_date: 0,
            saw_email: 0,
            saw_text: 0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            sum: 0.0,
            num_count: 0,
        })
        .collect();

    let mut row_hashes: HashSet<u64> = HashSet::new();
    let mut row_count = 0usize;
    let mut duplicate_rows = 0usize;

    for line in lines {
        row_count += 1;
        let h = crate::atomic_io::fnv1a_64(line.as_bytes());
        if !row_hashes.insert(h) {
            duplicate_rows += 1;
        }
        let fields = parse_delimited_line(line, dialect.delimiter);
        for (idx, acc) in accs.iter_mut().enumerate() {
            let raw = fields.get(idx).map(|s| s.trim()).unwrap_or("");
            if raw.is_empty() || raw.eq_ignore_ascii_case("null") || raw.eq_ignore_ascii_case("na") {
                acc.nulls += 1;
                continue;
            }
            if !acc.unique_cap_hit {
                if acc.uniques.len() >= MAX_UNIQUE_TRACKED {
                    acc.unique_cap_hit = true;
                } else {
                    acc.uniques.insert(raw.to_string());
                }
            }
            let normalized_num = if dialect.decimal_comma {
                raw.replace(',', ".")
            } else {
                raw.to_string()
            };
            if let Ok(i) = normalized_num.parse::<i64>() {
                acc.saw_int += 1;
                record_num(acc, i as f64);
            } else if let Ok(f) = normalized_num.parse::<f64>() {
                if f.is_finite() {
                    acc.saw_float += 1;
                    record_num(acc, f);
                } else {
                    acc.saw_text += 1;
                }
            } else if matches!(raw.to_ascii_lowercase().as_str(), "true" | "false" | "yes" | "no") {
                acc.saw_bool += 1;
            } else if looks_like_iso_date(raw) {
                acc.saw_date += 1;
            } else if raw.contains('@') && raw.contains('.') && !raw.contains(' ') {
                acc.saw_email += 1;
            } else {
                acc.saw_text += 1;
            }
        }
    }

    let columns = accs
        .into_iter()
        .map(|mut acc| {
            let non_null = row_count.saturating_sub(acc.nulls);
            let inferred_type = if non_null == 0 {
                InferredType::Empty
            } else if acc.saw_text > 0 {
                InferredType::Text
            } else if acc.saw_float > 0 && acc.saw_int + acc.saw_float == non_null {
                InferredType::Float
            } else if acc.saw_int == non_null {
                InferredType::Integer
            } else if acc.saw_bool == non_null {
                InferredType::Boolean
            } else if acc.saw_date == non_null {
                InferredType::Date
            } else if acc.saw_email == non_null {
                InferredType::Email
            } else {
                InferredType::Text
            };

            let (min, max, mean, median) = if acc.num_count > 0 {
                acc.nums.sort_by(|a, b| a.total_cmp(b));
                let med = if acc.nums.len() % 2 == 1 {
                    acc.nums[acc.nums.len() / 2]
                } else {
                    let mid = acc.nums.len() / 2;
                    (acc.nums[mid - 1] + acc.nums[mid]) * 0.5
                };
                (
                    Some(acc.min),
                    Some(acc.max),
                    Some(acc.sum / acc.num_count as f64),
                    Some(med),
                )
            } else {
                (None, None, None, None)
            };

            ColumnProfile {
                name: acc.name,
                total_rows: row_count,
                null_count: acc.nulls,
                unique_count: acc.uniques.len(),
                inferred_type,
                min,
                max,
                mean,
                median,
            }
        })
        .collect();

    DataProfile {
        row_count,
        column_count: col_count,
        duplicate_rows,
        delimiter: dialect.delimiter,
        columns,
    }
}

fn record_num(acc: &mut ColAcc, val: f64) {
    if val < acc.min {
        acc.min = val;
    }
    if val > acc.max {
        acc.max = val;
    }
    acc.sum += val;
    acc.num_count += 1;
    if acc.nums.len() < MAX_MEDIAN_SAMPLE {
        acc.nums.push(val);
    }
}

fn looks_like_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10
        && b[0..4].iter().all(|c| c.is_ascii_digit())
        && b[4] == b'-'
        && b[5..7].iter().all(|c| c.is_ascii_digit())
        && b[7] == b'-'
        && b[8..10].iter().all(|c| c.is_ascii_digit())
}

/// One-click duplicate row removal preserving header and first-seen order.
pub fn deduplicate_csv(input: &str) -> (String, usize) {
    let mut lines = input.lines();
    let Some(header) = lines.next() else {
        return (String::new(), 0);
    };
    let mut out = String::with_capacity(input.len());
    out.push_str(header);
    out.push('\n');
    let mut seen = HashSet::new();
    let mut removed = 0usize;
    for line in lines {
        if seen.insert(line) {
            out.push_str(line);
            out.push('\n');
        } else {
            removed += 1;
        }
    }
    (out, removed)
}

/// Generates a compact JSON array preview of the first `max_rows` rows.
pub fn csv_to_json_preview(input: &str, max_rows: usize) -> String {
    let dialect = detect_csv_dialect(input);
    let mut lines = input.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return "[]".to_string();
    };
    let headers = parse_delimited_line(header_line, dialect.delimiter);
    let mut out = String::from("[\n");
    let mut emitted = 0usize;
    for line in lines.take(max_rows) {
        if emitted > 0 {
            out.push_str(",\n");
        }
        let fields = parse_delimited_line(line, dialect.delimiter);
        out.push_str("  {");
        for (i, h) in headers.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let val = fields.get(i).map(|s| s.as_str()).unwrap_or("");
            out.push('"');
            escape_json(&mut out, h);
            out.push_str("\": \"");
            escape_json(&mut out, val);
            out.push('"');
        }
        out.push('}');
        emitted += 1;
    }
    out.push_str("\n]");
    out
}

fn escape_json(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
}
