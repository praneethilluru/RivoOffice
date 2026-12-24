// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Spreadsheet legacy formula repair (`_xlfn.` normalization, CSE array cleanup),
//! CSV/TSV encoding auto-detection, and locale delimiter/decimal normalization.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectedEncoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Windows1252,
    Iso88591,
    ShiftJis,
}

impl DetectedEncoding {
    pub fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "UTF-8 (BOM)",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Windows1252 => "Windows-1252",
            Self::Iso88591 => "ISO-8859-1",
            Self::ShiftJis => "Shift-JIS",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaRepair {
    pub original: String,
    pub normalized: String,
    pub stripped_xlfn_functions: Vec<String>,
    pub had_cse_array_wrapper: bool,
}

const MODERN_FUNCTIONS: &[&str] = &[
    "XLOOKUP", "XMATCH", "LET", "LAMBDA", "TEXTJOIN", "IFS", "SWITCH",
    "MAXIFS", "MINIFS", "FILTER", "SORT", "SORTBY", "UNIQUE", "SEQUENCE",
    "RANDARRAY", "CONCAT", "TEXTSPLIT", "TEXTBEFORE", "TEXTAFTER",
    "VSTACK", "HSTACK", "TOCOL", "TOROW", "WRAPROWS", "WRAPCOLS",
    "XIRR", "XNPV", "ISOMITTED", "MAKEARRAY", "BYROW", "BYCOL", "MAP", "REDUCE", "SCAN",
];

/// Normalizes legacy/modern Excel formula mismatches (`_xlfn.` prefixes and CSE `{=...}`).
pub fn repair_excel_formula(formula: &str) -> FormulaRepair {
    let mut s = formula.trim().to_string();
    let mut had_cse = false;
    if s.starts_with("{=") && s.ends_with('}') && s.len() >= 3 {
        s = format!("={}", &s[2..s.len() - 1]);
        had_cse = true;
    }

    let mut stripped = Vec::new();
    for &fn_name in MODERN_FUNCTIONS {
        let prefixed = format!("_xlfn.{fn_name}");
        let prefixed_upper = format!("_XLFN.{fn_name}");
        let xlws = format!("_xlfn._xlws.{fn_name}");
        for variant in [xlws.as_str(), prefixed.as_str(), prefixed_upper.as_str()] {
            if s.contains(variant) {
                s = s.replace(variant, fn_name);
                if !stripped.iter().any(|x| x == fn_name) {
                    stripped.push(fn_name.to_string());
                }
            }
        }
    }

    FormulaRepair {
        original: formula.to_string(),
        normalized: s,
        stripped_xlfn_functions: stripped,
        had_cse_array_wrapper: had_cse,
    }
}

/// Detects byte encoding (UTF-8, UTF-8 BOM, UTF-16 LE/BE, Shift-JIS, Windows-1252, ISO-8859-1)
/// and decodes safely to UTF-8 without panics or replacement crashes.
pub fn detect_and_decode_text(bytes: &[u8]) -> (DetectedEncoding, String) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return (
            DetectedEncoding::Utf8Bom,
            String::from_utf8_lossy(&bytes[3..]).into_owned(),
        );
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return (DetectedEncoding::Utf16Le, String::from_utf16_lossy(&units));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return (DetectedEncoding::Utf16Be, String::from_utf16_lossy(&units));
    }
    if let Ok(utf8) = std::str::from_utf8(bytes) {
        return (DetectedEncoding::Utf8, utf8.to_string());
    }

    // Heuristic check for Shift-JIS double-byte lead ranges (0x81..=0x9F, 0xE0..=0xEF).
    let sjis_pairs = bytes
        .windows(2)
        .filter(|w| {
            let lead = w[0];
            let trail = w[1];
            ((0x81..=0x9F).contains(&lead) || (0xE0..=0xEF).contains(&lead))
                && ((0x40..=0x7E).contains(&trail) || (0x80..=0xFC).contains(&trail))
        })
        .count();
    if sjis_pairs >= 4 && sjis_pairs * 4 >= bytes.len().min(512) {
        return (DetectedEncoding::ShiftJis, String::from_utf8_lossy(bytes).into_owned());
    }

    // Windows-1252 printable range 0x80..=0x9F check vs pure ISO-8859-1.
    let has_win1252 = bytes.iter().any(|&b| (0x80..=0x9F).contains(&b));
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        out.push(if has_win1252 { decode_win1252_byte(b) } else { b as char });
    }
    (
        if has_win1252 {
            DetectedEncoding::Windows1252
        } else {
            DetectedEncoding::Iso88591
        },
        out,
    )
}

fn decode_win1252_byte(b: u8) -> char {
    match b {
        0x80 => '€',
        0x82 => '‚',
        0x83 => 'ƒ',
        0x84 => '„',
        0x85 => '…',
        0x86 => '†',
        0x87 => '‡',
        0x88 => 'ˆ',
        0x89 => '‰',
        0x8A => 'Š',
        0x8B => '‹',
        0x8C => 'Œ',
        0x8E => 'Ž',
        0x91 => '‘',
        0x92 => '’',
        0x93 => '“',
        0x94 => '”',
        0x95 => '•',
        0x96 => '–',
        0x97 => '—',
        0x98 => '˜',
        0x99 => '™',
        0x9A => 'š',
        0x9B => '›',
        0x9C => 'œ',
        0x9E => 'ž',
        0x9F => 'Ÿ',
        _ => b as char,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvDialect {
    pub delimiter: char,
    pub decimal_comma: bool,
}

/// Auto-detects delimiter (`,`, `;`, `\t`, `|`) and European decimal comma convention.
pub fn detect_csv_dialect(text: &str) -> CsvDialect {
    let sample_lines: Vec<&str> = text.lines().take(20).filter(|l| !l.trim().is_empty()).collect();
    let candidates = [',', ';', '\t', '|'];
    let mut best = ',';
    let mut best_score = 0usize;

    for delim in candidates {
        let counts: Vec<usize> = sample_lines.iter().map(|l| l.matches(delim).count()).collect();
        let total: usize = counts.iter().sum();
        let consistent = counts.first().is_some_and(|&f| f > 0 && counts.iter().all(|&c| c == f));
        let score = if consistent { total * 2 + 1 } else { total };
        if score > best_score {
            best_score = score;
            best = delim;
        }
    }

    // Heuristic: semicolon delimiter with digit,digit decimals implies decimal comma.
    let decimal_comma = best == ';'
        && sample_lines.iter().any(|l| {
            let b = l.as_bytes();
            b.windows(3)
                .any(|w| w[0].is_ascii_digit() && w[1] == b',' && w[2].is_ascii_digit())
        });

    CsvDialect { delimiter: best, decimal_comma }
}

/// Normalizes a European or mixed-delimiter CSV/TSV string to standard comma-separated
/// UTF-8 CSV with dot decimals while properly quoting fields.
pub fn normalize_csv_to_utf8(input: &str) -> (String, CsvDialect) {
    let dialect = detect_csv_dialect(input);
    let mut out = String::with_capacity(input.len());
    for line in input.lines() {
        let fields = parse_delimited_line(line, dialect.delimiter);
        for (idx, field) in fields.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let val = if dialect.decimal_comma && is_decimal_comma_number(field) {
                field.replace(',', ".")
            } else {
                field.clone()
            };
            if val.contains(',') || val.contains('"') || val.contains('\n') {
                out.push('"');
                out.push_str(&val.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(&val);
            }
        }
        out.push('\n');
    }
    (out, dialect)
}

pub(crate) fn parse_delimited_line(line: &str, delim: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(ch);
            }
        } else if ch == '"' && cur.is_empty() {
            in_quotes = true;
        } else if ch == delim {
            fields.push(cur);
            cur = String::new();
        } else {
            cur.push(ch);
        }
    }
    fields.push(cur);
    fields
}

fn is_decimal_comma_number(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() {
        return false;
    }
    let body = t.strip_prefix('-').or_else(|| t.strip_prefix('+')).unwrap_or(t);
    let mut parts = body.split(',');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(a), Some(b), None) => {
            !a.is_empty() && !b.is_empty() && a.bytes().all(|c| c.is_ascii_digit()) && b.bytes().all(|c| c.is_ascii_digit())
        }
        _ => false,
    }
}
