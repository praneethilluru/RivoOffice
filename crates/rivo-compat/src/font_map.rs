// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Cross-OS metric-compatible font substitution table to eliminate
//! Windows ↔ macOS ↔ Linux line reflow and broken page breaks.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetOs {
    Windows,
    MacOs,
    Linux,
    Web,
}

impl TargetOs {
    pub fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Self::MacOs
        }
        #[cfg(target_os = "linux")]
        {
            Self::Linux
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            Self::Web
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FontSubstitutionBadge {
    pub original: String,
    pub substituted: String,
    pub width_scale: f32,
    pub metric_exact: bool,
    pub note: String,
}

struct Mapping {
    source: &'static str,
    linux_web: &'static str,
    macos: &'static str,
    windows: &'static str,
    width_scale: f32,
    metric_exact: bool,
}

const FONT_TABLE: &[Mapping] = &[
    Mapping { source: "calibri", linux_web: "Carlito", macos: "Carlito", windows: "Calibri", width_scale: 1.0, metric_exact: true },
    Mapping { source: "cambria", linux_web: "Caladea", macos: "Caladea", windows: "Cambria", width_scale: 1.0, metric_exact: true },
    Mapping { source: "arial", linux_web: "Liberation Sans", macos: "Helvetica", windows: "Arial", width_scale: 1.0, metric_exact: true },
    Mapping { source: "times new roman", linux_web: "Liberation Serif", macos: "Times", windows: "Times New Roman", width_scale: 1.0, metric_exact: true },
    Mapping { source: "courier new", linux_web: "Liberation Mono", macos: "Courier", windows: "Courier New", width_scale: 1.0, metric_exact: true },
    Mapping { source: "segoe ui", linux_web: "Inter", macos: "SF Pro Text", windows: "Segoe UI", width_scale: 0.99, metric_exact: false },
    Mapping { source: "aptos", linux_web: "Inter", macos: "Inter", windows: "Segoe UI", width_scale: 0.98, metric_exact: false },
    Mapping { source: "aptos display", linux_web: "Inter", macos: "Inter", windows: "Segoe UI", width_scale: 0.97, metric_exact: false },
    Mapping { source: "consolas", linux_web: "Liberation Mono", macos: "Menlo", windows: "Consolas", width_scale: 1.0, metric_exact: false },
    Mapping { source: "georgia", linux_web: "Liberation Serif", macos: "Georgia", windows: "Georgia", width_scale: 1.02, metric_exact: false },
    Mapping { source: "verdana", linux_web: "DejaVu Sans", macos: "Verdana", windows: "Verdana", width_scale: 1.0, metric_exact: false },
    Mapping { source: "tahoma", linux_web: "Liberation Sans", macos: "Helvetica Neue", windows: "Tahoma", width_scale: 0.96, metric_exact: false },
    Mapping { source: "trebuchet ms", linux_web: "Liberation Sans", macos: "Trebuchet MS", windows: "Trebuchet MS", width_scale: 0.99, metric_exact: false },
    Mapping { source: "palatino linotype", linux_web: "Liberation Serif", macos: "Palatino", windows: "Palatino Linotype", width_scale: 1.0, metric_exact: false },
    Mapping { source: "helvetica neue", linux_web: "Liberation Sans", macos: "Helvetica Neue", windows: "Arial", width_scale: 1.0, metric_exact: true },
    Mapping { source: "ms gothic", linux_web: "Noto Sans CJK JP", macos: "Hiragino Kaku Gothic ProN", windows: "MS Gothic", width_scale: 1.0, metric_exact: false },
    Mapping { source: "ms mincho", linux_web: "Noto Serif CJK JP", macos: "Hiragino Mincho ProN", windows: "MS Mincho", width_scale: 1.0, metric_exact: false },
    Mapping { source: "meiryo", linux_web: "Noto Sans CJK JP", macos: "Hiragino Sans", windows: "Meiryo", width_scale: 1.0, metric_exact: false },
    Mapping { source: "yu gothic", linux_web: "Noto Sans CJK JP", macos: "Hiragino Sans", windows: "Yu Gothic", width_scale: 1.0, metric_exact: false },
    Mapping { source: "malgun gothic", linux_web: "Noto Sans CJK KR", macos: "Apple SD Gothic Neo", windows: "Malgun Gothic", width_scale: 1.0, metric_exact: false },
    Mapping { source: "microsoft yahei", linux_web: "Noto Sans CJK SC", macos: "PingFang SC", windows: "Microsoft YaHei", width_scale: 1.0, metric_exact: false },
    Mapping { source: "simsun", linux_web: "Noto Serif CJK SC", macos: "Songti SC", windows: "SimSun", width_scale: 1.0, metric_exact: false },
    Mapping { source: "wingdings", linux_web: "Noto Sans Symbols", macos: "Apple Symbols", windows: "Wingdings", width_scale: 1.0, metric_exact: false },
    Mapping { source: "symbol", linux_web: "Noto Sans Symbols", macos: "Symbol", windows: "Symbol", width_scale: 1.0, metric_exact: true },
];

/// Resolves a metric-equivalent substitute font for `font_name` on `os`.
/// Returns `None` if no substitution is needed on the target OS.
pub fn substitute_font(font_name: &str, os: TargetOs) -> Option<FontSubstitutionBadge> {
    let key = font_name.trim().to_ascii_lowercase();
    let entry = FONT_TABLE.iter().find(|m| m.source == key)?;
    let target = match os {
        TargetOs::Windows => entry.windows,
        TargetOs::MacOs => entry.macos,
        TargetOs::Linux | TargetOs::Web => entry.linux_web,
    };
    if target.eq_ignore_ascii_case(font_name.trim()) {
        return None;
    }
    Some(FontSubstitutionBadge {
        original: font_name.trim().to_string(),
        substituted: target.to_string(),
        width_scale: entry.width_scale,
        metric_exact: entry.metric_exact,
        note: if entry.metric_exact {
            "Metric-compatible drop-in replacement (preserves line & page breaks)".to_string()
        } else {
            format!("Approximate fallback (glyph width scale {:.2}x)", entry.width_scale)
        },
    })
}

/// Maps a list of document font families to badges describing every substituted font.
pub fn build_substitution_badges(fonts: &[String], os: TargetOs) -> Vec<FontSubstitutionBadge> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for f in fonts {
        let key = f.trim().to_ascii_lowercase();
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        if let Some(badge) = substitute_font(f, os) {
            out.push(badge);
        }
    }
    out
}

/// Returns true if `font_name` is in the cross-OS metric-safe table.
pub fn is_known_office_font(font_name: &str) -> bool {
    let key = font_name.trim().to_ascii_lowercase();
    FONT_TABLE.iter().any(|m| m.source == key)
}
