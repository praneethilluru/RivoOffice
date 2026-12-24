// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! High-impact RivoOffice feature view-models shared across Desktop and Wasm:
//! - Original vs. Normalized side-by-side Layout Diff View
//! - Watermarked PDF Export Presets (`DRAFT`, `CONFIDENTIAL`, `INTERNAL`)
//! - Quick Export Presets (Markdown ↔ DOCX, Slides-to-PNG/Handout PDF, Sheet-to-JSON/TSV)
//! - Send-Safe Preflight action summary

/// Side-by-side comparison record for Original vs. Rivo-Normalized layout preview.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutDiffSummary {
    pub original_page_count: usize,
    pub normalized_page_count: usize,
    pub shifted_tables: Vec<String>,
    pub font_substitutions: Vec<(String, String)>,
    pub repaired_xml_nodes: Vec<String>,
    pub unlocked_soft_locks: usize,
}

impl LayoutDiffSummary {
    pub fn page_count_delta(&self) -> isize {
        self.normalized_page_count as isize - self.original_page_count as isize
    }

    pub fn has_visual_changes(&self) -> bool {
        self.original_page_count != self.normalized_page_count
            || !self.shifted_tables.is_empty()
            || !self.font_substitutions.is_empty()
            || !self.repaired_xml_nodes.is_empty()
    }
}

/// Built-in watermark presets for PDF export.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfWatermarkPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub text: &'static str,
    pub angle_deg: f32,
    pub opacity: f32,
    pub color_rgb: u32,
}

pub fn pdf_watermark_presets() -> &'static [PdfWatermarkPreset] {
    &[
        PdfWatermarkPreset {
            id: "draft",
            label: "DRAFT",
            text: "DRAFT",
            angle_deg: -35.0,
            opacity: 0.16,
            color_rgb: 0x10b981, // Alpine Emerald
        },
        PdfWatermarkPreset {
            id: "confidential",
            label: "CONFIDENTIAL",
            text: "CONFIDENTIAL",
            angle_deg: -35.0,
            opacity: 0.18,
            color_rgb: 0xdc2626, // Crimson
        },
        PdfWatermarkPreset {
            id: "internal",
            label: "INTERNAL",
            text: "INTERNAL USE ONLY",
            angle_deg: -35.0,
            opacity: 0.15,
            color_rgb: 0x334155, // Slate Charcoal
        },
    ]
}

/// Quick one-click export preset definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickExportPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub source_kind: &'static str,
    pub target_extension: &'static str,
}

pub fn quick_export_presets() -> &'static [QuickExportPreset] {
    &[
        QuickExportPreset { id: "docx-to-md", label: "Word → Markdown", source_kind: "docx", target_extension: "md" },
        QuickExportPreset { id: "md-to-docx", label: "Markdown → Word", source_kind: "md", target_extension: "docx" },
        QuickExportPreset { id: "pptx-to-png", label: "Slides → PNG Set", source_kind: "pptx", target_extension: "png" },
        QuickExportPreset { id: "pptx-to-handout", label: "Slides → Handout PDF", source_kind: "pptx", target_extension: "pdf" },
        QuickExportPreset { id: "xlsx-to-json", label: "Sheet → JSON", source_kind: "xlsx", target_extension: "json" },
        QuickExportPreset { id: "xlsx-to-tsv", label: "Sheet → TSV", source_kind: "xlsx", target_extension: "tsv" },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_diff_and_presets_behave_correctly() {
        let diff = LayoutDiffSummary {
            original_page_count: 10,
            normalized_page_count: 9,
            shifted_tables: vec!["Table 2: cell padding normalized".into()],
            font_substitutions: vec![("Calibri".into(), "Carlito".into())],
            repaired_xml_nodes: vec!["word/settings.xml".into()],
            unlocked_soft_locks: 1,
        };
        assert_eq!(diff.page_count_delta(), -1);
        assert!(diff.has_visual_changes());
        assert_eq!(pdf_watermark_presets().len(), 3);
        assert_eq!(quick_export_presets().len(), 6);
    }
}
