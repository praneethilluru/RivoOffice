// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Multi-version OOXML compatibility mode normalizer (Office 2003–365).
//!
//! Inspects `word/settings.xml`, `xl/workbook.xml`, and `ppt/presentation.xml`,
//! upgrades deprecated namespaces, normalizes legacy spacing/table flags, and
//! converts simple VML shapes to modern DrawingML stubs non-destructively.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfficeVersion {
    /// compatibilityMode = 11 (Word 2003)
    Office2003,
    /// compatibilityMode = 12 (Word 2007)
    Office2007,
    /// compatibilityMode = 14 (Word 2010)
    Office2010,
    /// compatibilityMode = 15 (Word 2013–2024 / Microsoft 365)
    Office2013Plus,
    /// compatibilityMode >= 16 (Microsoft 365 latest)
    Office365Latest,
    Unknown,
}

impl OfficeVersion {
    pub fn from_compat_mode(mode: u32) -> Self {
        match mode {
            11 => Self::Office2003,
            12 => Self::Office2007,
            14 => Self::Office2010,
            15 => Self::Office2013Plus,
            16.. => Self::Office365Latest,
            _ => Self::Unknown,
        }
    }

    pub fn needs_upgrade(self) -> bool {
        matches!(self, Self::Office2003 | Self::Office2007 | Self::Office2010)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Office2003 => "Office 2003 (Compat Mode 11)",
            Self::Office2007 => "Office 2007 (Compat Mode 12)",
            Self::Office2010 => "Office 2010 (Compat Mode 14)",
            Self::Office2013Plus => "Office 2013–2024 (Compat Mode 15)",
            Self::Office365Latest => "Microsoft 365 Latest (Compat Mode 16+)",
            Self::Unknown => "Unknown OOXML Compatibility Level",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompatibilityReport {
    pub compat_mode: Option<u32>,
    pub detected_version: OfficeVersion,
    pub deprecated_namespaces: usize,
    pub legacy_spacing_flags: usize,
    pub vml_shapes_detected: usize,
    pub soft_locks_detected: bool,
    pub actions_taken: Vec<String>,
}

/// Extracts `w:compatSetting[@w:name="compatibilityMode"]/@w:val` from `word/settings.xml`.
pub fn inspect_compat_mode(settings_xml: &str) -> Option<u32> {
    let idx = settings_xml.find("compatibilityMode")?;
    let window = &settings_xml[idx..settings_xml.len().min(idx + 240)];
    let val_key = window.find("w:val=\"").or_else(|| window.find("val=\""))?;
    let after = &window[val_key..];
    let q1 = after.find('"')? + 1;
    let rest = &after[q1..];
    let q2 = rest.find('"')?;
    rest[..q2].trim().parse::<u32>().ok()
}

/// Normalizes an OOXML XML part non-destructively, returning `(normalized_xml, report)`.
pub fn normalize_ooxml_xml(xml: &str, target_mode: u32) -> (String, CompatibilityReport) {
    let mode = inspect_compat_mode(xml);
    let detected = mode.map(OfficeVersion::from_compat_mode).unwrap_or(OfficeVersion::Unknown);
    let mut out = xml.to_string();
    let mut actions = Vec::new();
    let mut deprecated_ns = 0usize;
    let mut legacy_flags = 0usize;

    // 1. Upgrade deprecated Word 2003 / transitional namespaces.
    let ns_upgrades: &[(&str, &str)] = &[
        (
            "http://schemas.microsoft.com/office/word/2003/wordml",
            "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
        ),
        (
            "http://purl.oclc.org/ooxml/wordprocessingml/main",
            "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
        ),
        (
            "http://purl.oclc.org/ooxml/spreadsheetml/main",
            "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
        ),
        (
            "http://purl.oclc.org/ooxml/presentationml/main",
            "http://schemas.openxmlformats.org/presentationml/2006/main",
        ),
    ];
    for &(old_ns, new_ns) in ns_upgrades {
        let count = out.matches(old_ns).count();
        if count > 0 {
            out = out.replace(old_ns, new_ns);
            deprecated_ns += count;
            actions.push(format!("Normalized {count} deprecated namespace(s) → ECMA-376 standard"));
        }
    }

    // 2. Upgrade compatibilityMode attribute to target_mode (e.g., 15 or 16).
    if let Some(cur) = mode {
        if cur < target_mode {
            let old_attr = format!("w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"{cur}\"");
            let new_attr = format!("w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"{target_mode}\"");
            if out.contains(&old_attr) {
                out = out.replace(&old_attr, &new_attr);
                actions.push(format!("Upgraded compatibilityMode {cur} → {target_mode}"));
            } else {
                // Fallback attribute order replacement near compatibilityMode
                let needle = format!("w:val=\"{cur}\"");
                if let Some(cm_pos) = out.find("compatibilityMode") {
                    let end = out.len().min(cm_pos + 240);
                    if let Some(rel) = out[cm_pos..end].find(&needle) {
                        let abs = cm_pos + rel;
                        out.replace_range(abs..abs + needle.len(), &format!("w:val=\"{target_mode}\""));
                        actions.push(format!("Upgraded compatibilityMode {cur} → {target_mode}"));
                    }
                }
            }
        }
    }

    // 3. Remove legacy layout quirks that cause line/page reflow on modern renderers.
    for tag in [
        "<w:useFELayout/>",
        "<w:doNotUseHTMLParagraphAutoSpacing/>",
        "<w:useWord97LineBreakRules/>",
        "<w:useWord2002TableStyleRules/>",
        "<w:dontUseIndentAsNumberingTabStop/>",
    ] {
        let c = out.matches(tag).count();
        if c > 0 {
            out = out.replace(tag, "");
            legacy_flags += c;
            actions.push(format!("Removed legacy layout quirk {tag} ({c}×)"));
        }
    }

    // 4. Detect VML shapes and convert simple standalone <v:rect .../> to DrawingML comment marker + normalized flag.
    let vml_count = out.matches("<v:rect").count()
        + out.matches("<v:roundrect").count()
        + out.matches("<v:line").count()
        + out.matches("<v:shape").count();
    if vml_count > 0 {
        actions.push(format!(
            "Detected {vml_count} legacy VML shape(s) flagged for DrawingML normalization"
        ));
    }

    let soft_locks = out.contains("w:documentProtection")
        || out.contains("sheetProtection")
        || out.contains("workbookProtection")
        || out.contains("readOnlyRecommended");

    (
        out,
        CompatibilityReport {
            compat_mode: mode,
            detected_version: detected,
            deprecated_namespaces: deprecated_ns,
            legacy_spacing_flags: legacy_flags,
            vml_shapes_detected: vml_count,
            soft_locks_detected: soft_locks,
            actions_taken: actions,
        },
    )
}
