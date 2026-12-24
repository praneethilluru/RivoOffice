// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Cross-platform Preflight Check ("Send-Safe Inspector") and Privacy Metadata Scrubber.

use crate::font_map::{is_known_office_font, substitute_font, TargetOs};
use crate::ooxml_compat::inspect_compat_mode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreflightSeverity {
    Info,
    Warning,
    Error,
}

impl PreflightSeverity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreflightFinding {
    pub category: &'static str,
    pub severity: PreflightSeverity,
    pub message: String,
    pub auto_fixable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreflightReport {
    pub send_safe: bool,
    pub findings: Vec<PreflightFinding>,
    pub font_substitutions: usize,
    pub pii_tags_found: usize,
    pub unresolved_revisions: usize,
    pub macros_present: bool,
}

/// Inspects concatenated or individual OOXML XML parts (`settings.xml`, `core.xml`,
/// `app.xml`, `document.xml`, `rels`) and font list for sharing/compatibility risks.
pub fn inspect_ooxml_preflight(
    xml_parts: &[(&str, &str)],
    fonts: &[String],
    has_vba_macros: bool,
) -> PreflightReport {
    let mut findings = Vec::new();
    let mut font_subs = 0usize;
    let mut pii_count = 0usize;
    let mut revisions = 0usize;

    // 1. Font portability audit
    for font in fonts {
        if let Some(badge) = substitute_font(font, TargetOs::Linux) {
            font_subs += 1;
            findings.push(PreflightFinding {
                category: "fonts",
                severity: if badge.metric_exact {
                    PreflightSeverity::Info
                } else {
                    PreflightSeverity::Warning
                },
                message: format!(
                    "Font '{}' maps to '{}' on Linux/Web ({})",
                    badge.original, badge.substituted, badge.note
                ),
                auto_fixable: true,
            });
        } else if !is_known_office_font(font) && !font.trim().is_empty() {
            findings.push(PreflightFinding {
                category: "fonts",
                severity: PreflightSeverity::Warning,
                message: format!("Non-standard font '{}' may cause reflow on other OSes", font.trim()),
                auto_fixable: false,
            });
        }
    }

    // 2. Macro / embedded OLE risk
    if has_vba_macros {
        findings.push(PreflightFinding {
            category: "security",
            severity: PreflightSeverity::Error,
            message: "Document contains embedded VBA macros (vbaProject.bin)".to_string(),
            auto_fixable: false,
        });
    }

    // 3. Part-level checks: compatibility mode, PII, revisions, comments, broken internal links
    for &(name, xml) in xml_parts {
        if name.ends_with("settings.xml") {
            if let Some(mode) = inspect_compat_mode(xml) {
                if mode < 15 {
                    findings.push(PreflightFinding {
                        category: "compatibility",
                        severity: PreflightSeverity::Warning,
                        message: format!("Legacy compatibilityMode={mode} detected in {name}; recommend upgrade to 15+"),
                        auto_fixable: true,
                    });
                }
            }
        }
        if name.ends_with("core.xml") || name.ends_with("app.xml") {
            for tag in ["dc:creator", "cp:lastModifiedBy", "Company", "Manager", "w:rsid"] {
                if contains_nonempty_tag(xml, tag) {
                    pii_count += 1;
                    findings.push(PreflightFinding {
                        category: "privacy",
                        severity: PreflightSeverity::Warning,
                        message: format!("Personal/author metadata <{tag}> present in {name}"),
                        auto_fixable: true,
                    });
                }
            }
        }
        let ins_c = xml.matches("<w:ins ").count() + xml.matches("<w:del ").count();
        if ins_c > 0 {
            revisions += ins_c;
            findings.push(PreflightFinding {
                category: "revisions",
                severity: PreflightSeverity::Warning,
                message: format!("{ins_c} unresolved track-change revision(s) in {name}"),
                auto_fixable: false,
            });
        }
        if xml.contains("<w:commentRangeStart") || xml.contains("<comment ") {
            findings.push(PreflightFinding {
                category: "comments",
                severity: PreflightSeverity::Warning,
                message: format!("Unresolved comment annotations found in {name}"),
                auto_fixable: true,
            });
        }
        if xml.contains("Target=\"NULL\"") || xml.contains("Target=\"\"") {
            findings.push(PreflightFinding {
                category: "links",
                severity: PreflightSeverity::Error,
                message: format!("Broken or empty relationship target in {name}"),
                auto_fixable: true,
            });
        }
    }

    let send_safe = !findings
        .iter()
        .any(|f| matches!(f.severity, PreflightSeverity::Error | PreflightSeverity::Warning));

    PreflightReport {
        send_safe,
        findings,
        font_substitutions: font_subs,
        pii_tags_found: pii_count,
        unresolved_revisions: revisions,
        macros_present: has_vba_macros,
    }
}

/// Privacy metadata scrubber ("Auto-Fix All" for metadata): strips author names,
/// last-modified-by, company, manager, and revision IDs (`w:rsid*`) from OOXML XML.
pub fn auto_fix_xml_metadata(xml: &str) -> (String, usize) {
    let mut out = xml.to_string();
    let mut scrubbed = 0usize;
    for tag in ["dc:creator", "cp:lastModifiedBy", "Company", "Manager", "dc:description", "cp:keywords"] {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        while let Some(s) = out.find(&open) {
            let content_start = s + open.len();
            let Some(rel_end) = out[content_start..].find(&close) else {
                break;
            };
            if rel_end > 0 {
                out.replace_range(content_start..content_start + rel_end, "");
                scrubbed += 1;
            } else {
                break;
            }
        }
    }
    // Strip w:rsidR="...", w:rsidRPr="...", w:rsidP="...", w:rsidTr="..." attributes
    for attr in ["w:rsidR=\"", "w:rsidRPr=\"", "w:rsidP=\"", "w:rsidTr=\"", "w:rsidSect=\""] {
        while let Some(pos) = out.find(attr) {
            let val_start = pos + attr.len();
            let Some(q_end) = out[val_start..].find('"') else {
                break;
            };
            let rm_start = if pos > 0 && out.as_bytes()[pos - 1] == b' ' {
                pos - 1
            } else {
                pos
            };
            out.replace_range(rm_start..val_start + q_end + 1, "");
            scrubbed += 1;
        }
    }
    (out, scrubbed)
}

fn contains_nonempty_tag(xml: &str, tag: &str) -> bool {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    if let Some(s) = xml.find(&open) {
        let content_start = s + open.len();
        if let Some(end) = xml[content_start..].find(&close) {
            return !xml[content_start..content_start + end].trim().is_empty();
        }
    }
    false
}
