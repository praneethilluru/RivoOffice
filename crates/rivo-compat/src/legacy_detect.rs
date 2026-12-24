// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Magic-byte detection for legacy binary Office formats (`.doc`, `.xls`, `.ppt`,
//! `.rtf`), OOXML archives, encrypted packages, and optional local converter bridge.

use std::path::{Path, PathBuf};

/// OLE2 Compound File Binary Format signature (Office 97–2003).
pub const OLE2_MAGIC: &[u8; 8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
/// ZIP local file header signature (OOXML / ODF).
pub const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";
/// ZIP empty archive signature.
pub const ZIP_EMPTY_MAGIC: &[u8; 4] = b"PK\x05\x06";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DetectedFormat {
    Docx,
    Xlsx,
    Pptx,
    Odf,
    /// Legacy binary Word 97–2003 (.doc) detected by magic bytes / stream markers.
    LegacyDoc { extension_mismatch: bool },
    /// Legacy binary Excel 97–2003 (.xls).
    LegacyXls { extension_mismatch: bool },
    /// Legacy binary PowerPoint 97–2003 (.ppt).
    LegacyPpt { extension_mismatch: bool },
    /// Password-protected / encrypted OLE2 container (MS-OFFCRYPTO).
    EncryptedOffice,
    /// Generic OLE2/CFBF container whose inner stream could not be uniquely classified.
    LegacyOle2Unknown,
    Rtf,
    Pdf,
    CsvOrTsv,
    PlainText,
    Unknown,
}

impl DetectedFormat {
    pub fn is_legacy_binary(&self) -> bool {
        matches!(
            self,
            Self::LegacyDoc { .. }
                | Self::LegacyXls { .. }
                | Self::LegacyPpt { .. }
                | Self::LegacyOle2Unknown
        )
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Docx => "Modern Word (.docx)",
            Self::Xlsx => "Modern Excel (.xlsx)",
            Self::Pptx => "Modern PowerPoint (.pptx)",
            Self::Odf => "OpenDocument (.odt/.ods/.odp)",
            Self::LegacyDoc { .. } => "Legacy Word 97–2003 (.doc OLE2)",
            Self::LegacyXls { .. } => "Legacy Excel 97–2003 (.xls OLE2)",
            Self::LegacyPpt { .. } => "Legacy PowerPoint 97–2003 (.ppt OLE2)",
            Self::EncryptedOffice => "Encrypted Office Container (MS-OFFCRYPTO)",
            Self::LegacyOle2Unknown => "Legacy OLE2/CFBF Binary Container",
            Self::Rtf => "Rich Text Format (.rtf)",
            Self::Pdf => "PDF Document (.pdf)",
            Self::CsvOrTsv => "Delimited Text (.csv/.tsv)",
            Self::PlainText => "Plain Text",
            Self::Unknown => "Unknown Format",
        }
    }
}

fn contains_utf16le_ascii(haystack: &[u8], needle: &str) -> bool {
    let pat: Vec<u8> = needle.bytes().flat_map(|b| [b, 0u8]).collect();
    if pat.is_empty() || haystack.len() < pat.len() {
        return false;
    }
    haystack.windows(pat.len()).any(|w| w.eq_ignore_ascii_case(&pat))
}

fn contains_ascii(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// Detects the true underlying file format from magic bytes and stream markers,
/// flagging extension mismatches (e.g., a legacy `.doc` renamed to `.docx`).
pub fn detect_format(bytes: &[u8], file_name_hint: Option<&str>) -> DetectedFormat {
    let ext = file_name_hint
        .and_then(|n| Path::new(n).extension())
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    if bytes.starts_with(OLE2_MAGIC) {
        if contains_utf16le_ascii(bytes, "EncryptedPackage")
            || contains_utf16le_ascii(bytes, "EncryptionInfo")
        {
            return DetectedFormat::EncryptedOffice;
        }
        if contains_utf16le_ascii(bytes, "WordDocument") {
            let mismatch = matches!(ext.as_str(), "docx" | "docm" | "dotx");
            return DetectedFormat::LegacyDoc { extension_mismatch: mismatch };
        }
        if contains_utf16le_ascii(bytes, "Workbook") || contains_utf16le_ascii(bytes, "Book") {
            let mismatch = matches!(ext.as_str(), "xlsx" | "xlsm" | "xlsb" | "xltx");
            return DetectedFormat::LegacyXls { extension_mismatch: mismatch };
        }
        if contains_utf16le_ascii(bytes, "PowerPoint Document") {
            let mismatch = matches!(ext.as_str(), "pptx" | "pptm" | "potx" | "ppsx");
            return DetectedFormat::LegacyPpt { extension_mismatch: mismatch };
        }
        return DetectedFormat::LegacyOle2Unknown;
    }

    if bytes.starts_with(ZIP_MAGIC) || bytes.starts_with(ZIP_EMPTY_MAGIC) {
        if contains_ascii(bytes, b"word/") {
            return DetectedFormat::Docx;
        }
        if contains_ascii(bytes, b"xl/") {
            return DetectedFormat::Xlsx;
        }
        if contains_ascii(bytes, b"ppt/") {
            return DetectedFormat::Pptx;
        }
        if contains_ascii(bytes, b"application/vnd.oasis.opendocument")
            || contains_ascii(bytes, b"content.xml")
        {
            return DetectedFormat::Odf;
        }
        return match ext.as_str() {
            "docx" | "docm" | "dotx" => DetectedFormat::Docx,
            "xlsx" | "xlsm" | "xlsb" | "xltx" => DetectedFormat::Xlsx,
            "pptx" | "pptm" | "potx" | "ppsx" => DetectedFormat::Pptx,
            "odt" | "ods" | "odp" => DetectedFormat::Odf,
            _ => DetectedFormat::Unknown,
        };
    }

    let trimmed = {
        let mut s = bytes;
        if s.starts_with(&[0xEF, 0xBB, 0xBF]) {
            s = &s[3..];
        }
        while let Some((&b, rest)) = s.split_first() {
            if b.is_ascii_whitespace() {
                s = rest;
            } else {
                break;
            }
        }
        s
    };

    if trimmed.starts_with(b"{\\rtf") {
        return DetectedFormat::Rtf;
    }
    if trimmed.starts_with(b"%PDF-") {
        return DetectedFormat::Pdf;
    }
    if matches!(ext.as_str(), "csv" | "tsv") {
        return DetectedFormat::CsvOrTsv;
    }
    if !bytes.is_empty() && bytes.iter().take(512).all(|&b| b >= 0x09 && b != 0x7F) {
        return DetectedFormat::PlainText;
    }
    DetectedFormat::Unknown
}

/// Lightweight pure-Rust RTF text extractor preserving paragraph breaks and hex escapes.
/// Allows opening `.rtf` files cleanly even when no external converter is installed.
pub fn extract_rtf_text(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    let mut group_depth = 0i32;
    let mut skip_depth: Option<i32> = None;

    while i < bytes.len() {
        let b = bytes[i];
        match b {
            b'{' => {
                group_depth += 1;
                i += 1;
                // Detect destination groups to skip (fonttbl, colortbl, stylesheet, info, pict).
                if skip_depth.is_none() && i < bytes.len() && bytes[i] == b'\\' {
                    let tail = &input[i..input.len().min(i + 20)];
                    if tail.starts_with("\\fonttbl")
                        || tail.starts_with("\\colortbl")
                        || tail.starts_with("\\stylesheet")
                        || tail.starts_with("\\info")
                        || tail.starts_with("\\pict")
                        || tail.starts_with("\\*")
                    {
                        skip_depth = Some(group_depth);
                    }
                }
            }
            b'}' => {
                if skip_depth == Some(group_depth) {
                    skip_depth = None;
                }
                group_depth = (group_depth - 1).max(0);
                i += 1;
            }
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    break;
                }
                let next = bytes[i];
                if next == b'\'' && i + 2 < bytes.len() {
                    if let (Some(h1), Some(h2)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                        let ch = (h1 << 4) | h2;
                        if skip_depth.is_none() {
                            out.push(ch as char);
                        }
                    }
                    i += 3;
                } else if next == b'\\' || next == b'{' || next == b'}' {
                    if skip_depth.is_none() {
                        out.push(next as char);
                    }
                    i += 1;
                } else if next.is_ascii_alphabetic() {
                    let start = i;
                    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = &input[start..i];
                    let neg = if i < bytes.len() && bytes[i] == b'-' {
                        i += 1;
                        true
                    } else {
                        false
                    };
                    let num_start = i;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    let num_str = &input[num_start..i];
                    if i < bytes.len() && bytes[i] == b' ' {
                        i += 1;
                    }
                    if skip_depth.is_none() {
                        match word {
                            "par" | "line" => out.push('\n'),
                            "tab" => out.push('\t'),
                            "u" => {
                                if let Ok(mut code) = num_str.parse::<i32>() {
                                    if neg {
                                        code = -code;
                                    }
                                    if code < 0 {
                                        code += 65536;
                                    }
                                    if let Some(ch) = u32::try_from(code).ok().and_then(char::from_u32) {
                                        out.push(ch);
                                    }
                                    // Skip ANSI fallback char after \uN if present
                                    if i < bytes.len() && bytes[i] == b'?' {
                                        i += 1;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                } else {
                    i += 1;
                }
            }
            b'\r' | b'\n' => i += 1,
            _ => {
                if skip_depth.is_none() {
                    if let Some(ch) = input[i..].chars().next() {
                        out.push(ch);
                        i += ch.len_utf8();
                        continue;
                    }
                }
                i += 1;
            }
        }
    }
    out.trim().to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Searches for a locally installed LibreOffice executable for optional,
/// zero-cloud legacy binary conversion (`.doc`/`.xls`/`.ppt` → `.docx`/`.xlsx`/`.pptx`).
pub fn detect_libreoffice() -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(target_os = "windows") {
        &[
            r"C:\Program Files\LibreOffice\program\soffice.exe",
            r"C:\Program Files (x86)\LibreOffice\program\soffice.exe",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "/Applications/LibreOffice.app/Contents/MacOS/soffice",
            "/opt/homebrew/bin/soffice",
            "/usr/local/bin/soffice",
        ]
    } else {
        &[
            "/usr/bin/libreoffice",
            "/usr/bin/soffice",
            "/usr/local/bin/libreoffice",
            "/snap/bin/libreoffice",
        ]
    };

    for path in candidates {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }

    // Check PATH without spawning any subprocesses.
    if let Some(path_var) = std::env::var_os("PATH") {
        let names: &[&str] = if cfg!(target_os = "windows") {
            &["soffice.exe", "libreoffice.exe"]
        } else {
            &["libreoffice", "soffice"]
        };
        for dir in std::env::split_paths(&path_var) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}
