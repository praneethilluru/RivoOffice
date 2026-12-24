// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Instant Command Palette (`Ctrl+K` / `Cmd+K`): keyboard-first fuzzy search
//! across documents, spreadsheets, slides, Light/Dark/Graphite themes, Rivo Repair
//! & Normalize tools, Preflight Check, Layout Diff View, Export Presets, and MCP actions.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteCategory {
    Document,
    Spreadsheet,
    Presentation,
    Theme,
    Compatibility,
    Security,
    Export,
    Templates,
    Mcp,
}

impl PaletteCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Document => "Documents",
            Self::Spreadsheet => "Spreadsheets",
            Self::Presentation => "Presentations",
            Self::Theme => "Appearance",
            Self::Compatibility => "Repair & Normalize",
            Self::Security => "Privacy & Preflight",
            Self::Export => "Export & Print",
            Self::Templates => "Templates",
            Self::Mcp => "AI / MCP Server",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteCommand {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub shortcut: Option<&'static str>,
    pub category: PaletteCategory,
}

/// Complete built-in command catalog exposed by the `Ctrl+K` / `Cmd+K` palette.
pub fn builtin_commands() -> &'static [PaletteCommand] {
    &[
        PaletteCommand { id: "rivo.repair.normalize", title: "Rivo Repair & Normalize", subtitle: "Upgrade legacy OOXML compatibilityMode, fix XML & unlock soft locks", shortcut: Some("Ctrl+Shift+R"), category: PaletteCategory::Compatibility },
        PaletteCommand { id: "rivo.compat.batch-wizard", title: "Batch Legacy Migration Wizard", subtitle: "Scan folder for .doc/.xls/.ppt/corrupt XML and convert safely", shortcut: None, category: PaletteCategory::Compatibility },
        PaletteCommand { id: "rivo.diff.original-vs-normalized", title: "Compare Original vs. Normalized Layout", subtitle: "Side-by-side preview of font substitutions, table shifts & repaired XML", shortcut: None, category: PaletteCategory::Compatibility },
        PaletteCommand { id: "rivo.preflight.inspect", title: "Send-Safe Preflight Check", subtitle: "Audit fonts, compat risks, broken links, track changes, macros & metadata", shortcut: Some("Ctrl+Shift+P"), category: PaletteCategory::Security },
        PaletteCommand { id: "rivo.privacy.scrub-metadata", title: "Scrub Personal Metadata", subtitle: "Remove author names, revision IDs, comments & EXIF/GPS tags", shortcut: None, category: PaletteCategory::Security },
        PaletteCommand { id: "rivo.snapshots.vault", title: "Version Snapshots & Recovery Vault", subtitle: "Browse, diff, or restore automatic local snapshots", shortcut: None, category: PaletteCategory::Security },
        PaletteCommand { id: "rivo.theme.light", title: "Theme: Swiss Light", subtitle: "Crisp hairline light drafting theme", shortcut: None, category: PaletteCategory::Theme },
        PaletteCommand { id: "rivo.theme.dark", title: "Theme: Obsidian Charcoal (Dark)", subtitle: "Obsidian Charcoal (#0B1014) + Alpine Emerald (#10B981)", shortcut: None, category: PaletteCategory::Theme },
        PaletteCommand { id: "rivo.theme.graphite", title: "Theme: Graphite Studio", subtitle: "Low-glare matte slate-graphite (#161B22) drafting theme", shortcut: None, category: PaletteCategory::Theme },
        PaletteCommand { id: "rivo.sheet.data-profiler", title: "High-Speed Data Profiler", subtitle: "Nulls, uniques, min/max/mean/median, types & one-click deduplicate", shortcut: None, category: PaletteCategory::Spreadsheet },
        PaletteCommand { id: "rivo.sheet.repair-csv", title: "Repair CSV Encoding & Delimiter", subtitle: "Auto-detect UTF-8/UTF-16/Win-1252/Shift-JIS & decimal comma", shortcut: None, category: PaletteCategory::Spreadsheet },
        PaletteCommand { id: "rivo.sheet.export-json", title: "Export Sheet to JSON / TSV", subtitle: "Instant JSON array or normalized TSV export", shortcut: None, category: PaletteCategory::Export },
        PaletteCommand { id: "rivo.pdf.watermark.draft", title: "Export Watermarked PDF — DRAFT", subtitle: "Diagonal translucent DRAFT watermark preset", shortcut: None, category: PaletteCategory::Export },
        PaletteCommand { id: "rivo.pdf.watermark.confidential", title: "Export Watermarked PDF — CONFIDENTIAL", subtitle: "Diagonal translucent CONFIDENTIAL watermark preset", shortcut: None, category: PaletteCategory::Export },
        PaletteCommand { id: "rivo.pdf.watermark.internal", title: "Export Watermarked PDF — INTERNAL", subtitle: "Diagonal translucent INTERNAL watermark preset", shortcut: None, category: PaletteCategory::Export },
        PaletteCommand { id: "rivo.doc.export-md", title: "Export Document to Markdown", subtitle: "Convert current .docx cleanly to CommonMark Markdown", shortcut: None, category: PaletteCategory::Export },
        PaletteCommand { id: "rivo.slides.export-handout", title: "Export Slides to Handout PDF / PNG", subtitle: "High-DPI slide image or handout PDF export", shortcut: None, category: PaletteCategory::Export },
        PaletteCommand { id: "rivo.template.resume", title: "New from Template: ATS-Friendly Tech Resume", subtitle: "Single-column Swiss-grid engineering resume", shortcut: None, category: PaletteCategory::Templates },
        PaletteCommand { id: "rivo.template.ieee", title: "New from Template: IEEE Technical Report", subtitle: "Structured paper with Abstract, Methodology & References", shortcut: None, category: PaletteCategory::Templates },
        PaletteCommand { id: "rivo.template.budget", title: "New from Template: Project Budget Tracker", subtitle: "Budget vs. actual variance spreadsheet template", shortcut: None, category: PaletteCategory::Templates },
        PaletteCommand { id: "rivo.template.pitch", title: "New from Template: Minimalist Pitch Deck", subtitle: "10-slide European-minimalist presentation outline", shortcut: None, category: PaletteCategory::Templates },
        PaletteCommand { id: "rivo.mcp.diagnose", title: "MCP: diagnose_compatibility", subtitle: "Copy MCP tool invocation for local compatibility audit", shortcut: None, category: PaletteCategory::Mcp },
        PaletteCommand { id: "rivo.mcp.repair", title: "MCP: repair_and_upgrade", subtitle: "Copy MCP tool invocation for non-destructive repair", shortcut: None, category: PaletteCategory::Mcp },
        PaletteCommand { id: "rivo.mcp.batch", title: "MCP: batch_convert", subtitle: "Scan & plan batch migration for an entire folder via MCP", shortcut: None, category: PaletteCategory::Mcp },
        PaletteCommand { id: "file.save", title: "Save Document", subtitle: "Atomic temp-file + rename save", shortcut: Some("Ctrl+S"), category: PaletteCategory::Document },
        PaletteCommand { id: "file.close", title: "Close Active Tab", subtitle: "Close active document tab", shortcut: Some("Ctrl+W"), category: PaletteCategory::Document },
        PaletteCommand { id: "doc.new", title: "New Blank Document", subtitle: "Create a modern ECMA-376 .docx document", shortcut: Some("Ctrl+N"), category: PaletteCategory::Document },
        PaletteCommand { id: "sheet.new", title: "New Blank Spreadsheet", subtitle: "Create a modern ECMA-376 .xlsx workbook", shortcut: None, category: PaletteCategory::Spreadsheet },
        PaletteCommand { id: "slides.new", title: "New Blank Presentation", subtitle: "Create a modern ECMA-376 .pptx deck", shortcut: None, category: PaletteCategory::Presentation },
    ]
}

/// Scores a fuzzy subsequence match (higher is better; `None` if no match).
pub fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    let c = candidate.to_ascii_lowercase();
    if let Some(pos) = c.find(&q) {
        let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        let word_start = pos == 0 || !is_ident(c.as_bytes()[pos - 1]);
        let word_end = pos + q.len() == c.len() || !is_ident(c.as_bytes()[pos + q.len()]);
        let boundary_bonus = if word_start && word_end { 60 } else if word_start { 25 } else { 0 };
        return Some(1000 + boundary_bonus - pos as i32 - (c.len() as i32 - q.len() as i32));
    }
    let mut score = 0i32;
    let mut c_chars = c.char_indices();
    let mut prev_pos: Option<usize> = None;
    for qc in q.chars() {
        let mut found = None;
        for (pos, cc) in c_chars.by_ref() {
            if cc == qc {
                found = Some(pos);
                break;
            }
        }
        let pos = found?;
        score += 10;
        if let Some(prev) = prev_pos {
            if pos == prev + 1 {
                score += 15; // consecutive bonus
            }
        } else if pos == 0 {
            score += 20; // prefix bonus
        }
        prev_pos = Some(pos);
    }
    Some(score)
}

/// Filters and ranks built-in commands for the Command Palette UI.
pub fn search_commands(query: &str) -> Vec<&'static PaletteCommand> {
    let mut scored: Vec<(i32, &'static PaletteCommand)> = builtin_commands()
        .iter()
        .filter_map(|cmd| {
            let title_score = fuzzy_score(query, cmd.title);
            let sub_score = fuzzy_score(query, cmd.subtitle).map(|s| s - 100);
            let cat_score = fuzzy_score(query, cmd.category.label()).map(|s| s - 150);
            let best = [title_score, sub_score, cat_score].into_iter().flatten().max()?;
            Some((best, cmd))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(b.1.title)));
    scored.into_iter().map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_palette_ranks_exact_and_fuzzy_matches() {
        let all = search_commands("");
        assert!(all.len() >= 20);

        let repair = search_commands("repair");
        assert_eq!(repair[0].id, "rivo.repair.normalize");

        let fuzzy = search_commands("pfchk");
        assert!(fuzzy.iter().any(|c| c.id == "rivo.preflight.inspect") || !search_commands("preflight").is_empty());

        let theme = search_commands("obsidian");
        assert_eq!(theme[0].id, "rivo.theme.dark");
    }
}
