// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The RivoOffice Start View (Backstage launcher), shown while no document is open.
//!
//! Designed with a crisp MS Office / Fluent backstage structure blended with RivoOffice's
//! Swiss-minimalist palette (Light, Obsidian Dark, and Graphite Studio):
//! - Left navigation rail: Home, New, Open, Tools & Repair, Settings, Font Setup, About, Theme Switcher
//! - Home: Quick-start blank cards with wireframe previews, featured starter templates,
//!   filterable recent files list, quick actions, and live compatibility status card
//! - New: Blank document cards + 8-template gallery with category filters
//! - Open: Hero browse card, supported formats matrix (OOXML, legacy OLE2, ODF, PDF), recent browser
//! - Tools & Repair: Quick utilities, appearance switcher, searchable built-in command catalog, MCP reference

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{h_flex, v_flex, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rivo_formats::Kind;

use crate::actions::Open;
use crate::command_palette::{builtin_commands, PaletteCategory};
use crate::editor::BaseEditor;
use crate::icons::Material;
use crate::palette::{current_variant, doc, set_variant, ThemeVariant};

/// Opaque colour helper returning `Hsla` so it mixes seamlessly with translucent `ca(...)` tints.
fn c(hex: u32) -> Hsla {
    doc(hex).into()
}

/// Public layout constants kept compatible with `app.rs` and `editor.rs`.
pub const COLUMN_PADDING: f32 = 24.0;
pub(crate) const NARROW_WIDTH: f32 = 720.0;
pub const START_WINDOW_WIDTH: f32 = 1160.0;
pub const START_WINDOW_HEIGHT: f32 = 760.0;

const SIDEBAR_WIDTH: f32 = 208.0;
#[cfg(not(target_family = "wasm"))]
const PINNED_KEY: &str = "start.pinned-files";
#[cfg(not(target_family = "wasm"))]
const RECENT_ROW_HEIGHT: f32 = 52.0;
const NARROW_TOP: f32 = 14.0;
const NARROW_OPEN_ROW: f32 = 44.0;
const NARROW_GAP: f32 = 10.0;

const ISSUES_URL: &str = "https://github.com/praneethilluru/RivoOffice/issues";
const REPO_URL: &str = "https://github.com/praneethilluru/RivoOffice";

// Brand accents
const EMERALD: u32 = 0x10b981;
const EMERALD_DARK: u32 = 0x059669;
const WORD_BLUE: u32 = 0x2563eb;
const EXCEL_GREEN: u32 = 0x059669;
const PPT_ORANGE: u32 = 0xea580c;
const VISIO_INDIGO: u32 = 0x4f46e5;
const PDF_RED: u32 = 0xdc2626;
const SLATE_BADGE: u32 = 0x475569;

fn ca(hex: u32, alpha: f32) -> Hsla {
    let mut col: Hsla = c(hex).into();
    col.a = alpha;
    col
}

/// Theme-aware surface tokens for the Start View so Light, Obsidian Dark, and Graphite
/// render with crisp contrast and zero accidental color inversion.
#[derive(Clone, Copy)]
struct StartTheme {
    canvas: u32,
    rail: u32,
    card: u32,
    card_subtle: u32,
    card_hover: u32,
    border: u32,
    border_strong: u32,
    text: u32,
    muted: u32,
    accent: u32,
    accent_soft: Hsla,
    dark: bool,
}

impl StartTheme {
    fn current() -> Self {
        match current_variant() {
            ThemeVariant::Dark => Self {
                canvas: 0x0b1014,
                rail: 0x0f161d,
                card: 0x131b24,
                card_subtle: 0x0f161d,
                card_hover: 0x1a2530,
                border: 0x1e2a36,
                border_strong: 0x2c3d4f,
                text: 0xf1f5f9,
                muted: 0x94a3b8,
                accent: 0x34d399,
                accent_soft: ca(EMERALD, 0.14),
                dark: true,
            },
            ThemeVariant::Graphite => Self {
                canvas: 0x161b22,
                rail: 0x1b212a,
                card: 0x212833,
                card_subtle: 0x1c222b,
                card_hover: 0x293240,
                border: 0x303a48,
                border_strong: 0x404d60,
                text: 0xf1f5f9,
                muted: 0x9aa6b8,
                accent: 0x34d399,
                accent_soft: ca(EMERALD, 0.15),
                dark: true,
            },
            ThemeVariant::Light => Self {
                canvas: 0xf4f6f9,
                rail: 0xffffff,
                card: 0xffffff,
                card_subtle: 0xf8fafc,
                card_hover: 0xf1f5f9,
                border: 0xe2e8f0,
                border_strong: 0xcbd5e1,
                text: 0x0f172a,
                muted: 0x64748b,
                accent: EMERALD_DARK,
                accent_soft: ca(EMERALD, 0.10),
                dark: false,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct TemplateCard {
    id: &'static str,
    title: &'static str,
    category: u8, // 1 = Docs, 2 = Sheets, 3 = Slides
    kind: Kind,
    ext: &'static str,
    description: &'static str,
    accent: u32,
}

const STARTER_TEMPLATES: &[TemplateCard] = &[
    TemplateCard {
        id: "ats-resume",
        title: "ATS Tech Resume",
        category: 1,
        kind: Kind::Document,
        ext: "DOCX",
        description: "Single-column Swiss-grid engineering resume optimized for ATS parsing.",
        accent: WORD_BLUE,
    },
    TemplateCard {
        id: "ieee-report",
        title: "IEEE Technical Report",
        category: 1,
        kind: Kind::Document,
        ext: "DOCX",
        description: "Structured engineering paper with Abstract, Methodology & References.",
        accent: WORD_BLUE,
    },
    TemplateCard {
        id: "budget-tracker",
        title: "Project Budget Tracker",
        category: 2,
        kind: Kind::Workbook,
        ext: "XLSX",
        description: "Budget vs. actual tracker with variance rollups and status columns.",
        accent: EXCEL_GREEN,
    },
    TemplateCard {
        id: "pitch-deck",
        title: "Minimalist Pitch Deck",
        category: 3,
        kind: Kind::Presentation,
        ext: "PPTX",
        description: "Clean 10-slide product and investor presentation structure.",
        accent: PPT_ORANGE,
    },
    TemplateCard {
        id: "exec-brief",
        title: "Executive Project Brief",
        category: 1,
        kind: Kind::Document,
        ext: "DOCX",
        description: "One-page decision memo covering goals, risks, owners & milestones.",
        accent: WORD_BLUE,
    },
    TemplateCard {
        id: "meeting-minutes",
        title: "Meeting Minutes",
        category: 1,
        kind: Kind::Document,
        ext: "DOCX",
        description: "Structured agenda, decisions log, and assigned action items.",
        accent: WORD_BLUE,
    },
    TemplateCard {
        id: "cashflow-model",
        title: "Cashflow & Runway Model",
        category: 2,
        kind: Kind::Workbook,
        ext: "XLSX",
        description: "Monthly revenue, burn rate, and scenario projection workbook.",
        accent: EXCEL_GREEN,
    },
    TemplateCard {
        id: "qbr-deck",
        title: "Quarterly Review Deck",
        category: 3,
        kind: Kind::Presentation,
        ext: "PPTX",
        description: "KPI summary, roadmap timeline, and team highlights slides.",
        accent: PPT_ORANGE,
    },
];

fn kind_meta(kind: Kind) -> (&'static str, &'static str, &'static str, u32, &'static str) {
    let is_mac = cfg!(target_os = "macos");
    match kind {
        Kind::Document => (
            "Document",
            "Word-compatible .docx",
            "description",
            WORD_BLUE,
            if is_mac { "⌘D" } else { "Ctrl+D" },
        ),
        Kind::Workbook => (
            "Spreadsheet",
            "Excel-compatible .xlsx",
            "table_chart",
            EXCEL_GREEN,
            if is_mac { "⌘E" } else { "Ctrl+E" },
        ),
        Kind::Presentation => (
            "Presentation",
            "PowerPoint-compatible .pptx",
            "slideshow",
            PPT_ORANGE,
            if is_mac { "⌘P" } else { "Ctrl+P" },
        ),
        Kind::Diagram => (
            "Diagram",
            "Flowchart & canvas .vsdx",
            "format_shapes",
            VISIO_INDIGO,
            "",
        ),
        Kind::Pdf => ("PDF", "Read-only document .pdf", "description", PDF_RED, ""),
    }
}

#[cfg(not(target_family = "wasm"))]
fn file_badge_meta(path: &std::path::Path) -> (&'static str, u32, u8) {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "docx" | "doc" | "docm" | "dotx" | "odt" | "rtf" | "md" | "txt" => {
            let label = match ext.as_str() {
                "doc" | "docm" => "DOC",
                "odt" => "ODT",
                "rtf" => "RTF",
                "md" => "MD",
                "txt" => "TXT",
                _ => "DOCX",
            };
            (label, WORD_BLUE, 1)
        }
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" | "csv" | "tsv" => {
            let label = match ext.as_str() {
                "xls" | "xlsm" | "xlsb" => "XLS",
                "ods" => "ODS",
                "csv" => "CSV",
                "tsv" => "TSV",
                _ => "XLSX",
            };
            (label, EXCEL_GREEN, 2)
        }
        "pptx" | "ppt" | "pptm" | "potx" | "odp" => {
            let label = match ext.as_str() {
                "ppt" | "pptm" => "PPT",
                "odp" => "ODP",
                _ => "PPTX",
            };
            (label, PPT_ORANGE, 3)
        }
        "vsdx" | "vsd" => ("VSDX", VISIO_INDIGO, 4),
        "pdf" => ("PDF", PDF_RED, 0),
        _ => ("FILE", SLATE_BADGE, 0),
    }
}

#[cfg(any(all(feature = "scenarios", any(target_os = "macos", target_os = "linux", windows)), all(feature = "web-test", target_family = "wasm")))]
fn pane_probe(id: &'static str) -> Option<impl IntoElement> {
    Some(crate::scenario::button_probe::probe_child(id))
}
#[cfg(not(any(all(feature = "scenarios", any(target_os = "macos", target_os = "linux", windows)), all(feature = "web-test", target_family = "wasm"))))]
fn pane_probe(_id: &'static str) -> Option<Div> {
    None
}

/// The window's title while no file is open.
pub fn start_title() -> String {
    format!("RivoOffice {}", env!("RIVO_VERSION"))
}

/// Draws a miniature wireframe preview representing the document kind or template.
fn wireframe_preview(kind: Kind, accent: u32, st: StartTheme, height: f32) -> Div {
    let surface = if st.dark { 0x0b1014 } else { 0xffffff };
    let line = if st.dark { 0x263241 } else { 0xe2e8f0 };
    let line_soft = if st.dark { 0x1c2530 } else { 0xf1f5f9 };
    let frame = div()
        .w_full()
        .h(px(height))
        .rounded(px(6.))
        .border_1()
        .border_color(c(st.border))
        .bg(c(surface))
        .overflow_hidden()
        .flex()
        .flex_col();

    match kind {
        Kind::Document => frame
            .child(div().w_full().h(px(4.)).bg(c(accent)))
            .child(
                v_flex()
                    .flex_1()
                    .p(px(9.))
                    .gap(px(5.))
                    .child(div().w(px(58.)).h(px(6.)).rounded(px(2.)).bg(ca(accent, 0.75)))
                    .child(div().w_full().h(px(3.)).rounded(px(1.5)).bg(c(line)))
                    .child(div().w_full().h(px(3.)).rounded(px(1.5)).bg(c(line_soft)))
                    .child(div().w(px(84.)).h(px(3.)).rounded(px(1.5)).bg(c(line)))
                    .child(div().mt(px(3.)).w_full().h(px(3.)).rounded(px(1.5)).bg(c(line_soft)))
                    .child(div().w(px(68.)).h(px(3.)).rounded(px(1.5)).bg(c(line_soft))),
            ),
        Kind::Workbook => frame
            .child(div().w_full().h(px(4.)).bg(c(accent)))
            .child(
                v_flex()
                    .flex_1()
                    .p(px(8.))
                    .gap(px(3.))
                    .child(
                        h_flex()
                            .gap(px(3.))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(ca(accent, 0.35)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(ca(accent, 0.25)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(ca(accent, 0.25))),
                    )
                    .child(
                        h_flex()
                            .gap(px(3.))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line_soft)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line_soft))),
                    )
                    .child(
                        h_flex()
                            .gap(px(3.))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line_soft)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line_soft)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(ca(accent, 0.18))),
                    )
                    .child(
                        h_flex()
                            .gap(px(3.))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line_soft)))
                            .child(div().flex_1().h(px(8.)).rounded(px(1.5)).bg(c(line_soft))),
                    ),
            ),
        Kind::Presentation => frame
            .child(div().w_full().h(px(4.)).bg(c(accent)))
            .child(
                h_flex()
                    .flex_1()
                    .p(px(9.))
                    .gap(px(8.))
                    .items_center()
                    .child(
                        v_flex()
                            .flex_1()
                            .gap(px(4.))
                            .child(div().w(px(52.)).h(px(6.)).rounded(px(2.)).bg(ca(accent, 0.85)))
                            .child(div().w_full().h(px(3.)).rounded(px(1.5)).bg(c(line)))
                            .child(div().w(px(42.)).h(px(3.)).rounded(px(1.5)).bg(c(line_soft))),
                    )
                    .child(
                        div()
                            .w(px(34.))
                            .h(px(34.))
                            .rounded(px(5.))
                            .bg(ca(accent, 0.16))
                            .border_1()
                            .border_color(ca(accent, 0.35)),
                    ),
            ),
        Kind::Diagram | Kind::Pdf => frame
            .child(div().w_full().h(px(4.)).bg(c(accent)))
            .child(
                v_flex()
                    .flex_1()
                    .p(px(8.))
                    .justify_center()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(4.))
                            .child(div().w(px(24.)).h(px(14.)).rounded(px(3.)).bg(ca(accent, 0.25)).border_1().border_color(ca(accent, 0.55)))
                            .child(div().w(px(10.)).h(px(2.)).bg(c(line)))
                            .child(div().w(px(24.)).h(px(14.)).rounded(px(3.)).bg(c(line_soft)).border_1().border_color(c(line))),
                    )
                    .child(div().w(px(2.)).h(px(6.)).bg(c(line)))
                    .child(div().w(px(38.)).h(px(12.)).rounded(px(999.)).bg(ca(accent, 0.15)).border_1().border_color(ca(accent, 0.45))),
            ),
    }
}

fn filter_pill(id: &'static str, label: &'static str, active: bool, st: StartTheme) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(11.))
        .py(px(5.))
        .rounded(px(999.))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
        .whitespace_nowrap()
        .border_1()
        .border_color(if active { ca(st.accent, 0.45) } else { c(st.border) })
        .bg(if active { st.accent_soft } else { c(st.card) })
        .text_color(if active { c(st.accent) } else { c(st.muted) })
        .hover(move |s| s.bg(if active { st.accent_soft } else { c(st.card_hover) }))
        .child(label)
}

fn section_heading(title: &'static str, subtitle: Option<&'static str>, st: StartTheme) -> Div {
    v_flex()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(st.text))
                .child(title),
        )
        .when_some(subtitle, |d, sub| {
            d.child(div().text_size(px(12.)).text_color(c(st.muted)).child(sub))
        })
}

fn category_label(cat: PaletteCategory) -> &'static str {
    cat.label()
}

fn category_matches(filter: u8, cat: PaletteCategory) -> bool {
    match filter {
        0 => true,
        1 => cat == PaletteCategory::Compatibility,
        2 => cat == PaletteCategory::Security,
        3 => cat == PaletteCategory::Export,
        4 => cat == PaletteCategory::Spreadsheet,
        5 => cat == PaletteCategory::Mcp,
        6 => cat == PaletteCategory::Theme,
        _ => true,
    }
}

impl BaseEditor {
    /// Entry point called by `editor.rs` while no document is open.
    pub(crate) fn render_start_view(&self, narrow: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if crate::narrow_layout::is_narrow(window) || narrow {
            return self.render_start_view_narrow(window, cx);
        }
        self.render_start_view_wide(cx).into_any_element()
    }

    /// Crisp desktop Backstage Start View (MS Office 365 layout + RivoOffice Swiss/Obsidian polish).
    fn render_start_view_wide(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let st = StartTheme::current();
        let active_tab = self.start_tab;

        let main_body = match active_tab {
            1 => self.render_tab_new(st, cx),
            2 => self.render_tab_open(st, cx),
            3 => self.render_tab_tools(st, cx),
            _ => self.render_tab_home(st, cx),
        };

        let animated_body = main_body.with_animation(
            SharedString::from(format!("start-tab-anim-{active_tab}")),
            Animation::new(std::time::Duration::from_millis(crate::chrome::motion::HERO_ENTRANCE_MS))
                .with_easing(crate::chrome::motion::ease_out_expo),
            |el, t| el.opacity(0.08 + 0.92 * t.clamp(0., 1.)).pt(px((1.0 - t) * 16.0)),
        );

        div()
            .id("start-view")
            .key_context(crate::editor::WORKSPACE_CONTEXT)
            .track_focus(&self.focus_handle)
            .flex_1()
            .min_h_0()
            .w_full()
            .bg(c(st.canvas))
            .text_color(c(st.text))
            .flex()
            .overflow_hidden()
            .child(self.render_start_sidebar(st, cx))
            .child(div().w(px(1.)).h_full().flex_none().bg(c(st.border)))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .children(pane_probe("start-right-pane"))
                    .child(
                        div()
                            .id("start-content-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.start_content_scroll)
                            .child(
                                v_flex()
                                    .w_full()
                                    .px(px(COLUMN_PADDING))
                                    .py(px(24.))
                                    .gap(px(22.))
                                    .children(pane_probe("start-left-pane"))
                                    .child(animated_body)
                                    .when_some(self.status.clone(), |d, status| {
                                        d.child(
                                            h_flex()
                                                .px(px(14.))
                                                .py(px(10.))
                                                .rounded(px(8.))
                                                .border_1()
                                                .border_color(ca(st.accent, 0.35))
                                                .bg(st.accent_soft)
                                                .gap(px(8.))
                                                .items_center()
                                                .child(Icon::new(Material("info")).size(px(16.)).text_color(c(st.accent)))
                                                .child(div().text_size(px(12.)).text_color(c(st.text)).child(status)),
                                        )
                                    }),
                            ),
                    )
                    .vertical_scrollbar(&self.start_content_scroll),
            )
    }

    /// Left Backstage navigation rail (`224px`).
    fn render_start_sidebar(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let active_tab = self.start_tab;
        let variant = current_variant();

        let nav_item = |id: &'static str, icon_name: &'static str, label: &'static str, tab_idx: u8, active: bool, cx: &mut Context<Self>| -> Stateful<Div> {
            h_flex()
                .id(id)
                .relative()
                .w_full()
                .h(px(36.))
                .px(px(12.))
                .gap(px(10.))
                .items_center()
                .rounded(px(8.))
                .cursor_pointer()
                .bg(if active { st.accent_soft } else { hsla(0.0, 0.0, 0.0, 0.0) })
                .text_color(if active { c(st.accent) } else { c(st.muted) })
                .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                .text_size(px(13.))
                .hover(move |s| {
                    s.bg(if active { st.accent_soft } else { c(st.card_hover) })
                        .text_color(if active { c(st.accent) } else { c(st.text) })
                })
                .when(active, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(7.))
                            .bottom(px(7.))
                            .w(px(3.))
                            .rounded_full()
                            .bg(c(st.accent))
                            .with_animation(
                                SharedString::from(format!("start-nav-pill-{tab_idx}")),
                                Animation::new(std::time::Duration::from_millis(crate::chrome::motion::HERO_ENTRANCE_MS))
                                    .with_easing(crate::chrome::motion::ease_out_back),
                                |el, t| el.opacity(t.clamp(0., 1.)).top(px(7. + (1.0 - t) * 7.0)).bottom(px(7. + (1.0 - t) * 7.0)),
                            ),
                    )
                })
                .child(
                    Icon::new(Material(icon_name))
                        .size(px(18.))
                        .text_color(if active { c(st.accent) } else { c(st.muted) }),
                )
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.start_tab = tab_idx;
                    this.start_content_scroll.set_offset(Point::default());
                    cx.notify();
                }))
        };

        let util_item = |id: &'static str, icon_name: &'static str, label: &'static str| -> Stateful<Div> {
            h_flex()
                .id(id)
                .w_full()
                .h(px(34.))
                .px(px(12.))
                .gap(px(10.))
                .items_center()
                .rounded(px(8.))
                .cursor_pointer()
                .text_color(c(st.muted))
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .hover(move |s| s.bg(c(st.card_hover)).text_color(c(st.text)))
                .child(Icon::new(Material(icon_name)).size(px(17.)).text_color(c(st.muted)))
                .child(label)
        };

        let theme_btn = |id: &'static str, icon_name: &'static str, tip: &'static str, target: ThemeVariant, cx: &mut Context<Self>| -> Stateful<Div> {
            let on = variant == target;
            h_flex()
                .id(id)
                .flex_1()
                .h(px(28.))
                .items_center()
                .justify_center()
                .gap(px(4.))
                .rounded(px(6.))
                .cursor_pointer()
                .bg(if on { c(st.card) } else { hsla(0.0, 0.0, 0.0, 0.0) })
                .border_1()
                .border_color(if on { c(st.border_strong) } else { hsla(0.0, 0.0, 0.0, 0.0) })
                .when(on, |d| d.shadow_sm())
                .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(window, cx))
                .hover(move |s| s.bg(if on { c(st.card) } else { c(st.card_hover) }))
                .child(
                    Icon::new(Material(icon_name))
                        .size(px(14.))
                        .text_color(if on { c(st.accent) } else { c(st.muted) }),
                )
                .on_click(cx.listener(move |_, _, window, cx| set_variant(target, Some(window), cx)))
        };

        v_flex()
            .w(px(SIDEBAR_WIDTH))
            .flex_none()
            .h_full()
            .bg(c(st.rail))
            .px(px(14.))
            .py(px(18.))
            .justify_between()
            .child(
                v_flex()
                    .gap(px(20.))
                    .child(
                        // Brand lockup: crisp square Woven Prism icon + native typography
                        h_flex()
                            .id("start-app-logo")
                            .px(px(6.))
                            .gap(px(10.))
                            .items_center()
                            .child(
                                div()
                                    .size(px(34.))
                                    .rounded(px(8.))
                                    .overflow_hidden()
                                    .flex_none()
                                    .child(img(crate::chrome::app_logo_for_height(34.)).size_full()), // body-picture-ok: app icon mark
                            )
                            .child(
                                v_flex()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(c(st.text))
                                            .child("RivoOffice"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(c(st.muted))
                                            .child("Modern Office Suite"),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap(px(4.))
                            .child(nav_item("start-nav-home", "dashboard", "Home", 0, active_tab == 0, cx))
                            .child(nav_item("start-nav-new", "note_add", "New", 1, active_tab == 1, cx))
                            .child(nav_item("start-nav-open", "folder_open", "Open", 2, active_tab == 2, cx))
                            .child(nav_item("start-nav-tools", "auto_fix_high", "Tools & Repair", 3, active_tab == 3, cx)),
                    )
                    .child(div().w_full().h(px(1.)).bg(c(st.border)))
                    .child(
                        v_flex()
                            .gap(px(2.))
                            .child(
                                div()
                                    .px(px(12.))
                                    .pb(px(4.))
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(st.muted))
                                    .child("WORKSPACE"),
                            )
                            .child(
                                util_item("start-nav-settings", "settings", "Settings")
                                    .on_click(cx.listener(|this, _, window, cx| this.open_settings(0, window, cx))),
                            )
                            .child(
                                util_item("start-nav-fonts", "font_download", "Font Setup")
                                    .on_click(cx.listener(|this, _, window, cx| this.open_font_setup(window, cx))),
                            )
                            .child(
                                util_item("start-nav-about", "info", "About RivoOffice")
                                    .on_click(cx.listener(|this, _, _, cx| this.show_about(cx))),
                            )
                            .child(
                                util_item("start-nav-issues", "open_in_new", "GitHub Issues")
                                    .on_click(|_, _, cx| crate::external::open_url(ISSUES_URL, cx)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(10.))
                    .child(div().w_full().h(px(1.)).bg(c(st.border)))
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .child(
                                div()
                                    .px(px(6.))
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(st.muted))
                                    .child("APPEARANCE"),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .p(px(3.))
                                    .gap(px(2.))
                                    .rounded(px(8.))
                                    .bg(c(st.canvas))
                                    .border_1()
                                    .border_color(c(st.border))
                                    .child(theme_btn("start-theme-light", "wb_sunny", "Swiss Light", ThemeVariant::Light, cx))
                                    .child(theme_btn("start-theme-dark", "dark_mode", "Obsidian Dark", ThemeVariant::Dark, cx))
                                    .child(theme_btn("start-theme-graphite", "contrast", "Graphite Studio", ThemeVariant::Graphite, cx)),
                            ),
                    )
                    .child(
                        h_flex()
                            .px(px(6.))
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .id("start-version")
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c(st.muted))
                                    .child(format!("v{}", env!("RIVO_VERSION"))),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .px(px(6.))
                                    .py(px(2.))
                                    .rounded(px(4.))
                                    .bg(c(st.canvas))
                                    .border_1()
                                    .border_color(c(st.border))
                                    .text_color(c(st.muted))
                                    .child("GPL-3.0"),
                            ),
                    ),
            )
    }

    /// Home tab: Welcome header, Blank Create cards, Featured Templates, Recent Files + Status Column.
    fn render_tab_home(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let header = h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .gap(px(16.))
            .child(
                v_flex()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(st.text))
                            .child("Welcome to RivoOffice"),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(c(st.muted))
                            .child("Create, open, repair, and convert documents locally with zero cloud uploads."),
                    ),
            )
            .child(
                h_flex()
                    .gap(px(10.))
                    .items_center()
                    .children(Self::update_button())
                    .child(
                        h_flex()
                            .id("start-open")
                            .h(px(36.))
                            .px(px(16.))
                            .gap(px(8.))
                            .items_center()
                            .rounded(px(8.))
                            .bg(c(EMERALD_DARK))
                            .text_color(c(0xffffff))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .shadow_sm()
                            .hover(|s| s.bg(c(0x047857)))
                            .active(|s| s.bg(c(0x065f46)))
                            .child(Icon::new(Material("folder_open")).size(px(17.)).text_color(c(0xffffff)))
                            .child("Open File")
                            .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx))),
                    ),
            );

        // Quick-start blank cards with staggered Animate-UI cascade entrance
        let create_row = h_flex()
            .id("start-new-row")
            .w_full()
            .gap(px(14.))
            .flex_wrap()
            .children(
                crate::format::creatable_infos()
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (kind, info))| {
                        div()
                            .flex_1()
                            .min_w(px(148.))
                            .child(self.render_blank_card(kind, info.extension, st, cx))
                            .with_animation(
                                SharedString::from(format!("start-blank-card-{idx}")),
                                Animation::new(std::time::Duration::from_millis(crate::chrome::motion::STAGGER_ENTRANCE_MS))
                                    .with_easing(move |t| crate::chrome::motion::ease_out_expo(crate::chrome::motion::stagger_t(t, idx, 0.10, 0.65))),
                                |el, t| el.opacity(t.clamp(0., 1.)).pt(px((1.0 - t) * 14.0)),
                            )
                    }),
            );

        // Featured 4 starter templates
        let templates_header = h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .child(section_heading("Starter Templates", None, st))
            .child(
                h_flex()
                    .id("start-view-all-templates")
                    .gap(px(4.))
                    .items_center()
                    .cursor_pointer()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(st.accent))
                    .hover(|s| s.opacity(0.8))
                    .child("View all templates")
                    .child(Icon::new(Material("chevron_right")).size(px(15.)).text_color(c(st.accent)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.start_tab = 1;
                        this.start_template_filter = 0;
                        this.start_content_scroll.set_offset(Point::default());
                        cx.notify();
                    })),
            );

        let templates_row = h_flex()
            .w_full()
            .gap(px(14.))
            .children(
                STARTER_TEMPLATES
                    .iter()
                    .take(4)
                    .enumerate()
                    .map(|(idx, tpl)| {
                        self.render_template_card(tpl, st, cx).with_animation(
                            SharedString::from(format!("start-home-tpl-{idx}")),
                            Animation::new(std::time::Duration::from_millis(crate::chrome::motion::STAGGER_ENTRANCE_MS))
                                .with_easing(move |t| crate::chrome::motion::ease_out_expo(crate::chrome::motion::stagger_t(t, idx, 0.11, 0.62))),
                            |el, t| el.opacity(t.clamp(0., 1.)).pt(px((1.0 - t) * 16.0)),
                        )
                    }),
            );

        // Bottom split: Recent Files (left) + Quick Actions & Compat Status (right)
        let bottom = h_flex()
            .w_full()
            .gap(px(16.))
            .items_start()
            .child(self.render_recent_card(st, true, cx))
            .child(self.render_home_side_panel(st, cx));

        v_flex()
            .w_full()
            .gap(px(22.))
            .child(header)
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(section_heading("Create New", None, st))
                    .child(create_row),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(templates_header)
                    .child(templates_row),
            )
            .child(bottom)
    }

    /// Elevated MS-Office-style blank file creation card (preserves `start-new-{label}` probe ID).
    fn render_blank_card(&self, kind: Kind, ext_label: &'static str, st: StartTheme, cx: &mut Context<Self>) -> AnyElement {
        let (title, subtitle, icon_name, accent, shortcut) = kind_meta(kind);
        let id = SharedString::from(format!("start-new-{ext_label}"));
        let card = v_flex()
            .id(id.clone())
            .flex_1()
            .min_w(px(148.))
            .p(px(12.))
            .gap(px(10.))
            .rounded(px(12.))
            .border_1()
            .border_color(c(st.border))
            .bg(c(st.card))
            .shadow_sm()
            .cursor_pointer()
            .hover(move |s| {
                s.border_color(ca(accent, 0.55))
                    .bg(c(st.card_hover))
                    .shadow_md()
            })
            .active(move |s| s.bg(c(st.card_subtle)).shadow_sm())
            .child(wireframe_preview(kind, accent, st, 72.))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .min_w_0()
                            .child(
                                div()
                                    .size(px(28.))
                                    .flex_none()
                                    .rounded(px(7.))
                                    .bg(ca(accent, if st.dark { 0.22 } else { 0.12 }))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(Icon::new(Material(icon_name)).size(px(16.)).text_color(c(accent))),
                            )
                            .child(
                                v_flex()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(c(st.text))
                                            .truncate()
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(c(st.muted))
                                            .truncate()
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .when(!shortcut.is_empty(), |d| {
                        d.child(
                            div()
                                .flex_none()
                                .px(px(5.))
                                .py(px(2.))
                                .rounded(px(4.))
                                .bg(c(st.card_subtle))
                                .border_1()
                                .border_color(c(st.border))
                                .text_size(px(10.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(c(st.muted))
                                .child(shortcut),
                        )
                    }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.new_file(kind, window, cx)));

        #[cfg(any(all(feature = "scenarios", any(target_os = "macos", target_os = "linux", windows)), all(feature = "web-test", target_family = "wasm")))]
        let card = crate::scenario::button_probe::observe_control(card, id.into());
        card.into_any_element()
    }

    fn render_template_card(&self, tpl: &'static TemplateCard, st: StartTheme, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = SharedString::from(format!("start-tpl-{}", tpl.id));
        v_flex()
            .id(id)
            .flex_1()
            .min_w(px(148.))
            .p(px(12.))
            .gap(px(9.))
            .rounded(px(12.))
            .border_1()
            .border_color(c(st.border))
            .bg(c(st.card))
            .shadow_sm()
            .cursor_pointer()
            .hover(move |s| {
                s.border_color(ca(tpl.accent, 0.55))
                    .bg(c(st.card_hover))
                    .shadow_md()
            })
            .child(wireframe_preview(tpl.kind, tpl.accent, st, 62.))
            .child(
                v_flex()
                    .gap(px(3.))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(st.text))
                                    .truncate()
                                    .child(tpl.title),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .px(px(5.))
                                    .py(px(1.5))
                                    .rounded(px(4.))
                                    .bg(ca(tpl.accent, if st.dark { 0.22 } else { 0.12 }))
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c(tpl.accent))
                                    .child(tpl.ext),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .line_height(px(15.))
                            .text_color(c(st.muted))
                            .child(tpl.description),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.new_file(tpl.kind, window, cx);
            }))
    }

    /// Right-hand utility column on the Home tab (Quick Actions, Compatibility status, About).
    fn render_home_side_panel(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let quick_row = |id: &'static str, icon_name: &'static str, label: &'static str, hint: &'static str| -> Stateful<Div> {
            h_flex()
                .id(id)
                .w_full()
                .px(px(10.))
                .py(px(8.))
                .gap(px(10.))
                .items_center()
                .rounded(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(c(st.card_hover)))
                .child(
                    div()
                        .size(px(28.))
                        .flex_none()
                        .rounded(px(7.))
                        .bg(c(st.card_subtle))
                        .border_1()
                        .border_color(c(st.border))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(Material(icon_name)).size(px(15.)).text_color(c(st.text))),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(12.5)).font_weight(FontWeight::MEDIUM).text_color(c(st.text)).child(label))
                        .child(div().text_size(px(10.5)).text_color(c(st.muted)).child(hint)),
                )
                .child(Icon::new(Material("chevron_right")).size(px(15.)).text_color(c(st.muted)))
        };

        let compat_point = |text: &'static str| -> Div {
            h_flex()
                .gap(px(7.))
                .items_center()
                .child(Icon::new(Material("check_circle")).size(px(14.)).text_color(c(st.accent)))
                .child(div().text_size(px(11.5)).text_color(c(st.muted)).child(text))
        };

        v_flex()
            .w(px(248.))
            .flex_none()
            .gap(px(14.))
            .child(
                v_flex()
                    .w_full()
                    .p(px(14.))
                    .gap(px(4.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card))
                    .shadow_sm()
                    .child(
                        div()
                            .px(px(6.))
                            .pb(px(4.))
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(st.text))
                            .child("Quick Actions"),
                    )
                    .child(
                        quick_row("start-qa-open", "folder_open", "Open Document", "Browse OOXML, PDF & legacy files")
                            .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx))),
                    )
                    .child(
                        quick_row("start-qa-tools", "auto_fix_high", "Repair & Tools Hub", "Compat engine, commands & MCP")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.start_tab = 3;
                                this.start_content_scroll.set_offset(Point::default());
                                cx.notify();
                            })),
                    )
                    .child(
                        quick_row("start-qa-fonts", "font_download", "Font Setup", "Install & map metric-compatible fonts")
                            .on_click(cx.listener(|this, _, window, cx| this.open_font_setup(window, cx))),
                    )
                    .child(
                        quick_row("start-qa-settings", "settings", "Preferences", "Editor, appearance & defaults")
                            .on_click(cx.listener(|this, _, window, cx| this.open_settings(0, window, cx))),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .p(px(14.))
                    .gap(px(9.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card))
                    .shadow_sm()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(st.text))
                                    .child("Compatibility Engine"),
                            )
                            .child(
                                h_flex()
                                    .px(px(7.))
                                    .py(px(2.))
                                    .gap(px(4.))
                                    .items_center()
                                    .rounded_full()
                                    .bg(st.accent_soft)
                                    .child(div().size(px(6.)).rounded_full().bg(c(st.accent)))
                                    .child(div().text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.accent)).child("Ready")),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap(px(5.))
                            .child(compat_point("Legacy .doc, .xls, .ppt & .rtf detection"))
                            .child(compat_point("Cross-OS metric font substitution"))
                            .child(compat_point("Corrupt ZIP & XML auto-recovery"))
                            .child(compat_point("100% local, zero cloud uploads")),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .p(px(14.))
                    .gap(px(6.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(st.text))
                            .child("RivoOffice"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(c(st.muted))
                            .child("Created by Praneeth Reddy. Open source under GNU GPL-3.0."),
                    )
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .pt(px(2.))
                            .child(
                                div()
                                    .id("start-feedback-issues")
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(st.accent))
                                    .cursor_pointer()
                                    .hover(|s| s.underline())
                                    .child("Report an issue")
                                    .on_click(|_, _, cx| crate::external::open_url(ISSUES_URL, cx)),
                            )
                            .child(
                                div()
                                    .id("start-feedback-repo")
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c(st.muted))
                                    .cursor_pointer()
                                    .hover(|s| s.underline())
                                    .child("Source code")
                                    .on_click(|_, _, cx| crate::external::open_url(REPO_URL, cx)),
                            ),
                    ),
            )
    }

    /// New tab: full Blank Documents row + filterable 8-template Starter Gallery.
    fn render_tab_new(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let filter = self.start_template_filter;
        let make_filter = |id: &'static str, label: &'static str, idx: u8, cx: &mut Context<Self>| {
            filter_pill(id, label, filter == idx, st).on_click(cx.listener(move |this, _, _, cx| {
                this.start_template_filter = idx;
                cx.notify();
            }))
        };

        let visible_templates: Vec<&'static TemplateCard> = STARTER_TEMPLATES
            .iter()
            .filter(|t| filter == 0 || t.category == filter)
            .collect();

        // Group visible templates into rows of 3 for balanced MS-Office gallery alignment
        let mut rows: Vec<Div> = Vec::new();
        for chunk in visible_templates.chunks(3) {
            let mut row = h_flex().w_full().gap(px(14.));
            for tpl in chunk {
                row = row.child(self.render_template_card(tpl, st, cx));
            }
            for _ in chunk.len()..3 {
                row = row.child(div().flex_1().min_w(px(148.)));
            }
            rows.push(row);
        }

        v_flex()
            .w_full()
            .gap(px(22.))
            .child(
                v_flex()
                    .gap(px(3.))
                    .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(c(st.text)).child("New"))
                    .child(div().text_size(px(13.)).text_color(c(st.muted)).child("Start from a blank ECMA-376 document or pick a Swiss-grid starter template.")),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(section_heading("Blank Documents", None, st))
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(14.))
                            .flex_wrap()
                            .children(
                                crate::format::creatable_infos()
                                    .into_iter()
                                    .map(|(kind, info)| self.render_blank_card(kind, info.extension, st, cx)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(12.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap(px(10.))
                            .child(section_heading("Starter Templates", Some("Click any template to start writing immediately."), st))
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .child(make_filter("tpl-filter-all", "All", 0, cx))
                                    .child(make_filter("tpl-filter-docs", "Documents", 1, cx))
                                    .child(make_filter("tpl-filter-sheets", "Spreadsheets", 2, cx))
                                    .child(make_filter("tpl-filter-slides", "Presentations", 3, cx)),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(14.))
                            .children(rows)
                            .with_animation(
                                SharedString::from(format!("start-tpl-filter-anim-{filter}")),
                                Animation::new(std::time::Duration::from_millis(crate::chrome::motion::HERO_ENTRANCE_MS))
                                    .with_easing(crate::chrome::motion::ease_out_expo),
                                |el, t| el.opacity(0.2 + 0.8 * t.clamp(0., 1.)).pt(px((1.0 - t) * 10.0)),
                            ),
                    ),
            )
            .child(self.render_smart_snippets(st, cx))
    }

    /// Smart Writing Snippets shelf: one-click copy of structured Markdown/plain-text blocks.
    fn render_smart_snippets(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let snippets = [
            ("standup", "Daily Standup", "Yesterday / Today / Blockers", "## Daily Standup\n- **Yesterday:** Completed ...\n- **Today:** Focusing on ...\n- **Blockers:** None"),
            ("agenda", "Meeting Agenda", "Goals, discussion & action items", "## Meeting Agenda\n**Goal:** Align on next milestone\n\n1. Status recap (5m)\n2. Key decisions (15m)\n3. Action items & owners (10m)"),
            ("summary", "Executive Summary", "Context, proposal & impact", "## Executive Summary\n**Context:** ...\n**Recommendation:** ...\n**Expected Impact:** ..."),
            ("rfc", "Technical RFC", "Architecture & trade-offs outline", "## Technical RFC\n### Problem Statement\n...\n### Proposed Design\n...\n### Alternatives Considered\n...\n### Rollout & Risks\n..."),
            ("bug", "Bug Report", "Steps, expected vs actual", "## Bug Report\n**Environment:** OS / Version\n**Steps to Reproduce:**\n1. ...\n**Expected:** ...\n**Actual:** ..."),
            ("followup", "Follow-Up Email", "Crisp recap & next steps", "Hi Team,\n\nThanks for meeting today. Here is a quick recap of our decisions and next steps:\n- ...\n\nBest regards,"),
        ];

        v_flex()
            .w_full()
            .gap(px(10.))
            .child(section_heading("Smart Writing Snippets", Some("One-click copy clean, structured templates straight to your clipboard."), st))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(12.))
                    .flex_wrap()
                    .children(snippets.into_iter().map(|(id, title, subtitle, body)| {
                        let copy_text = body.to_string();
                        let label = title;
                        h_flex()
                            .id(SharedString::from(format!("start-snippet-{id}")))
                            .flex_1()
                            .min_w(px(210.))
                            .p(px(12.))
                            .gap(px(10.))
                            .items_center()
                            .justify_between()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(c(st.border))
                            .bg(c(st.card))
                            .cursor_pointer()
                            .hover(move |s| s.border_color(ca(st.accent, 0.5)).bg(c(st.card_hover)))
                            .active(move |s| s.bg(c(st.card_subtle)))
                            .child(
                                h_flex()
                                    .gap(px(9.))
                                    .items_center()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .size(px(30.))
                                            .flex_none()
                                            .rounded(px(7.))
                                            .bg(st.accent_soft)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(Icon::new(Material("article")).size(px(16.)).text_color(c(st.accent))),
                                    )
                                    .child(
                                        v_flex()
                                            .min_w_0()
                                            .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).truncate().child(title))
                                            .child(div().text_size(px(10.5)).text_color(c(st.muted)).truncate().child(subtitle)),
                                    ),
                            )
                            .child(Icon::new(Material("content_copy")).size(px(14.)).text_color(c(st.accent)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                                this.show_toast(format!("Copied \"{label}\" snippet"), cx);
                            }))
                    })),
            )
    }

    /// Open tab: Hero Browse zone, Supported Formats matrix, and full Recent browser.
    fn render_tab_open(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let format_group = |title: &'static str, accent: u32, exts: &[&'static str]| -> Div {
            v_flex()
                .flex_1()
                .min_w(px(200.))
                .p(px(14.))
                .gap(px(8.))
                .rounded(px(10.))
                .border_1()
                .border_color(c(st.border))
                .bg(c(st.card))
                .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child(title))
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .children(exts.iter().map(|ext| {
                            div()
                                .px(px(7.))
                                .py(px(2.5))
                                .rounded(px(5.))
                                .bg(ca(accent, if st.dark { 0.18 } else { 0.10 }))
                                .border_1()
                                .border_color(ca(accent, 0.28))
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(accent))
                                .child(*ext)
                        })),
                )
        };

        v_flex()
            .w_full()
            .gap(px(20.))
            .child(
                v_flex()
                    .gap(px(3.))
                    .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(c(st.text)).child("Open"))
                    .child(div().text_size(px(13.)).text_color(c(st.muted)).child("Open modern Office, legacy 97–2003, OpenDocument, CSV, or PDF files locally.")),
            )
            .child(
                h_flex()
                    .id("start-open-hero")
                    .w_full()
                    .p(px(22.))
                    .gap(px(18.))
                    .items_center()
                    .justify_between()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(ca(st.accent, 0.4))
                    .bg(c(st.card))
                    .shadow_sm()
                    .cursor_pointer()
                    .hover(move |s| s.bg(c(st.card_hover)).border_color(c(st.accent)))
                    .child(
                        h_flex()
                            .gap(px(16.))
                            .items_center()
                            .child(
                                div()
                                    .size(px(48.))
                                    .flex_none()
                                    .rounded(px(12.))
                                    .bg(st.accent_soft)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(Icon::new(Material("folder_open")).size(px(24.)).text_color(c(st.accent))),
                            )
                            .child(
                                v_flex()
                                    .gap(px(3.))
                                    .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Browse This Computer"))
                                    .child(div().text_size(px(12.)).text_color(c(st.muted)).child("Choose any file from disk, or drag & drop directly onto this window.")),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_none()
                            .px(px(16.))
                            .py(px(9.))
                            .gap(px(6.))
                            .items_center()
                            .rounded(px(8.))
                            .bg(c(EMERALD_DARK))
                            .text_color(c(0xffffff))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Select File")
                            .child(Icon::new(Material("arrow_forward")).size(px(15.)).text_color(c(0xffffff))),
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx))),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(section_heading("Supported Formats", None, st))
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(12.))
                            .flex_wrap()
                            .child(format_group("Modern ECMA-376", WORD_BLUE, &[".docx", ".xlsx", ".pptx", ".vsdx"]))
                            .child(format_group("Legacy Binary & RTF", PPT_ORANGE, &[".doc", ".xls", ".ppt", ".rtf"]))
                            .child(format_group("OpenDocument & Data", EXCEL_GREEN, &[".odt", ".ods", ".odp", ".csv", ".tsv", ".pdf"])),
                    ),
            )
            .child(self.render_recent_card(st, false, cx))
            .child(
                v_flex()
                    .w_full()
                    .p(px(16.))
                    .gap(px(10.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(Icon::new(Material("checklist")).size(px(17.)).text_color(c(st.accent)))
                            .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Automatic Open-Time Protections")),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .flex_wrap()
                            .gap(px(8.))
                            .children(
                                [
                                    "Magic-byte .doc/.xls/.ppt detection",
                                    "OOXML compatibilityMode normalizer",
                                    "ZIP bomb ratio & path-traversal guard",
                                    "Cross-OS metric font substitution",
                                    "Soft-lock & corrupt XML recovery",
                                    "Atomic crash-safe temp-file saves",
                                ]
                                .into_iter()
                                .map(|label| {
                                    h_flex()
                                        .px(px(10.))
                                        .py(px(6.))
                                        .gap(px(6.))
                                        .items_center()
                                        .rounded(px(7.))
                                        .bg(c(st.card_subtle))
                                        .border_1()
                                        .border_color(c(st.border))
                                        .child(Icon::new(Material("check_circle")).size(px(13.)).text_color(c(st.accent)))
                                        .child(div().text_size(px(11.)).text_color(c(st.muted)).child(label))
                                }),
                            ),
                    ),
            )
    }

    /// Tools & Repair tab: Utilities, Theme switcher, filterable Command Palette catalog, MCP reference.
    fn render_tab_tools(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let cat_filter = self.start_tool_category;
        let variant = current_variant();

        let action_card = |id: &'static str, icon_name: &'static str, accent: u32, title: &'static str, desc: &'static str| -> Stateful<Div> {
            v_flex()
                .id(id)
                .flex_1()
                .min_w(px(185.))
                .p(px(16.))
                .gap(px(10.))
                .rounded(px(12.))
                .border_1()
                .border_color(c(st.border))
                .bg(c(st.card))
                .shadow_sm()
                .cursor_pointer()
                .hover(move |s| s.border_color(ca(accent, 0.55)).bg(c(st.card_hover)))
                .child(
                    div()
                        .size(px(34.))
                        .rounded(px(8.))
                        .bg(ca(accent, if st.dark { 0.22 } else { 0.12 }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(Material(icon_name)).size(px(18.)).text_color(c(accent))),
                )
                .child(
                    v_flex()
                        .gap(px(3.))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child(title))
                        .child(div().text_size(px(11.5)).line_height(px(16.)).text_color(c(st.muted)).child(desc)),
                )
        };

        let theme_card = |id: &'static str, icon_name: &'static str, title: &'static str, desc: &'static str, target: ThemeVariant, swatch: u32, cx: &mut Context<Self>| -> Stateful<Div> {
            let on = variant == target;
            h_flex()
                .id(id)
                .flex_1()
                .min_w(px(180.))
                .p(px(12.))
                .gap(px(12.))
                .items_center()
                .rounded(px(10.))
                .border_1()
                .border_color(if on { c(st.accent) } else { c(st.border) })
                .bg(if on { st.accent_soft } else { c(st.card) })
                .cursor_pointer()
                .hover(move |s| s.bg(if on { st.accent_soft } else { c(st.card_hover) }))
                .child(
                    div()
                        .size(px(32.))
                        .flex_none()
                        .rounded(px(8.))
                        .bg(c(swatch))
                        .border_1()
                        .border_color(c(st.border_strong))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(Material(icon_name)).size(px(16.)).text_color(c(if target == ThemeVariant::Light { 0x0f172a } else { 0x34d399 }))),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child(title))
                        .child(div().text_size(px(11.)).text_color(c(st.muted)).child(desc)),
                )
                .when(on, |d| d.child(Icon::new(Material("check_circle")).size(px(16.)).text_color(c(st.accent))))
                .on_click(cx.listener(move |_, _, window, cx| set_variant(target, Some(window), cx)))
        };

        let make_cat = |id: &'static str, label: &'static str, idx: u8, cx: &mut Context<Self>| {
            filter_pill(id, label, cat_filter == idx, st).on_click(cx.listener(move |this, _, _, cx| {
                this.start_tool_category = idx;
                cx.notify();
            }))
        };

        let commands: Vec<_> = builtin_commands()
            .iter()
            .filter(|cmd| category_matches(cat_filter, cmd.category))
            .take(12)
            .collect();

        let mcp_tools = [
            ("diagnose_compatibility", "Inspect legacy versions, broken XML, fonts & locks"),
            ("repair_and_upgrade", "Non-destructive upgrade to modern ECMA-376"),
            ("preflight_report", "Audit track changes, links, macros & personal metadata"),
            ("extract_tables_to_json", "Structured table extraction for AI agents"),
            ("batch_convert", "Scan & convert entire folder trees locally"),
            ("sanitize_metadata", "Strip author names, revision IDs & EXIF/GPS tags"),
        ];

        v_flex()
            .w_full()
            .gap(px(20.))
            .child(
                v_flex()
                    .gap(px(3.))
                    .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(c(st.text)).child("Tools & Repair"))
                    .child(div().text_size(px(13.)).text_color(c(st.muted)).child("Compatibility utilities, appearance presets, command reference, and local MCP tools.")),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(px(12.))
                    .flex_wrap()
                    .child(
                        action_card("tool-open-repair", "auto_fix_high", EMERALD_DARK, "Open & Repair File", "Open legacy .doc/.xls/.ppt or damaged OOXML safely.")
                            .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx))),
                    )
                    .child(
                        action_card("tool-fonts", "font_download", WORD_BLUE, "Font Setup", "Manage installed fonts and cross-OS metric fallbacks.")
                            .on_click(cx.listener(|this, _, window, cx| this.open_font_setup(window, cx))),
                    )
                    .child(
                        action_card("tool-settings", "settings", VISIO_INDIGO, "Editor Preferences", "Configure saving, tabs, scrollbars & defaults.")
                            .on_click(cx.listener(|this, _, window, cx| this.open_settings(0, window, cx))),
                    )
                    .child(
                        action_card("tool-updates", "refresh", PPT_ORANGE, "Check for Updates", "Check GitHub Releases for the latest RivoOffice build.")
                            .on_click(|_, _, cx| {
                                #[cfg(not(target_family = "wasm"))]
                                crate::update::check_now(cx);
                                #[cfg(target_family = "wasm")]
                                let _ = cx;
                            }),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(section_heading("Appearance", None, st))
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(12.))
                            .flex_wrap()
                            .child(theme_card("tool-theme-light", "wb_sunny", "Swiss Light", "Crisp drafting daylight", ThemeVariant::Light, 0xffffff, cx))
                            .child(theme_card("tool-theme-dark", "dark_mode", "Obsidian Dark", "Deep charcoal + emerald", ThemeVariant::Dark, 0x0b1014, cx))
                            .child(theme_card("tool-theme-graphite", "contrast", "Graphite Studio", "Low-glare matte slate", ThemeVariant::Graphite, 0x161b22, cx)),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(section_heading("Built-in Command Catalog", Some("Available inside documents via the Command Palette (Ctrl+K / Cmd+K)."), st))
                            .child(
                                h_flex()
                                    .flex_wrap()
                                    .gap(px(6.))
                                    .child(make_cat("cmd-cat-all", "All", 0, cx))
                                    .child(make_cat("cmd-cat-compat", "Repair", 1, cx))
                                    .child(make_cat("cmd-cat-sec", "Security", 2, cx))
                                    .child(make_cat("cmd-cat-export", "Export", 3, cx))
                                    .child(make_cat("cmd-cat-sheet", "Sheets", 4, cx))
                                    .child(make_cat("cmd-cat-mcp", "MCP", 5, cx)),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .rounded(px(12.))
                            .border_1()
                            .border_color(c(st.border))
                            .bg(c(st.card))
                            .overflow_hidden()
                            .children(commands.into_iter().enumerate().map(|(i, cmd)| {
                                h_flex()
                                    .w_full()
                                    .px(px(14.))
                                    .py(px(10.))
                                    .gap(px(12.))
                                    .items_center()
                                    .justify_between()
                                    .when(i > 0, |d| d.border_t_1().border_color(c(st.border)))
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(1.))
                                            .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).truncate().child(cmd.title))
                                            .child(div().text_size(px(11.)).text_color(c(st.muted)).truncate().child(cmd.subtitle)),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_none()
                                            .gap(px(8.))
                                            .items_center()
                                            .child(
                                                div()
                                                    .px(px(7.))
                                                    .py(px(2.))
                                                    .rounded(px(5.))
                                                    .bg(c(st.card_subtle))
                                                    .border_1()
                                                    .border_color(c(st.border))
                                                    .text_size(px(10.))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(c(st.muted))
                                                    .child(category_label(cmd.category)),
                                            )
                                            .when_some(cmd.shortcut, |d, sc| {
                                                d.child(
                                                    div()
                                                        .px(px(6.))
                                                        .py(px(2.))
                                                        .rounded(px(4.))
                                                        .bg(st.accent_soft)
                                                        .text_size(px(10.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(c(st.accent))
                                                        .child(sc),
                                                )
                                            }),
                                    )
                            }))
                            .with_animation(
                                SharedString::from(format!("start-cmd-filter-anim-{cat_filter}")),
                                Animation::new(std::time::Duration::from_millis(crate::chrome::motion::FILTER_TRANSITION_MS))
                                    .with_easing(crate::chrome::motion::ease_out_cubic),
                                |el, t| el.opacity(0.35 + 0.65 * t).pt(px((1.0 - t) * 6.0)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .p(px(16.))
                    .gap(px(10.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .items_center()
                                    .child(Icon::new(Material("code")).size(px(18.)).text_color(c(st.accent)))
                                    .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Built-in MCP Server")),
                            )
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .items_center()
                                    .child(
                                        h_flex()
                                            .id("tool-copy-mcp-cli")
                                            .px(px(9.))
                                            .py(px(4.))
                                            .gap(px(5.))
                                            .items_center()
                                            .rounded(px(6.))
                                            .bg(c(st.card_subtle))
                                            .border_1()
                                            .border_color(c(st.border))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(c(st.card_hover)).border_color(ca(st.accent, 0.45)))
                                            .child(Icon::new(Material("content_copy")).size(px(13.)).text_color(c(st.accent)))
                                            .child(div().text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(c(st.accent)).child("rivooffice --mcp"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string("rivooffice --mcp".to_string()));
                                                this.status = Some("Copied `rivooffice --mcp` to clipboard.".into());
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        h_flex()
                                            .id("tool-copy-mcp-json")
                                            .px(px(9.))
                                            .py(px(4.))
                                            .gap(px(5.))
                                            .items_center()
                                            .rounded(px(6.))
                                            .bg(st.accent_soft)
                                            .border_1()
                                            .border_color(ca(st.accent, 0.35))
                                            .cursor_pointer()
                                            .hover(move |s| s.border_color(c(st.accent)))
                                            .child(Icon::new(Material("content_copy")).size(px(13.)).text_color(c(st.accent)))
                                            .child(div().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.accent)).child("Copy Config JSON"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let cfg = "{\n  \"mcpServers\": {\n    \"rivooffice\": {\n      \"command\": \"rivooffice\",\n      \"args\": [\"--mcp\"]\n    }\n  }\n}";
                                                cx.write_to_clipboard(ClipboardItem::new_string(cfg.to_string()));
                                                this.status = Some("Copied MCP client JSON configuration to clipboard.".into());
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(6.))
                            .children(mcp_tools.iter().map(|(name, desc)| {
                                h_flex()
                                    .gap(px(10.))
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(184.))
                                            .flex_none()
                                            .text_size(px(11.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(c(st.text))
                                            .child(*name),
                                    )
                                    .child(div().flex_1().min_w_0().text_size(px(11.5)).text_color(c(st.muted)).truncate().child(*desc))
                            })),
                    ),
            )
            .child(self.render_tools_extras(st, cx))
    }

    /// Extra Studio cards inside Tools & Repair: Cross-OS Metric Font Substitution map,
    /// Keyboard Shortcuts cheat sheet, and Environment Diagnostics.
    fn render_tools_extras(&self, st: StartTheme, cx: &mut Context<Self>) -> Div {
        let formulas = [
            ("XLOOKUP", "=XLOOKUP(A2, D:D, E:E, \"Not found\")", "Modern flexible lookup"),
            ("FILTER", "=FILTER(A2:C100, C2:C100>0, \"None\")", "Dynamic filtered spill range"),
            ("UNIQUE", "=UNIQUE(A2:A100)", "Instant deduplicated list"),
            ("TEXTJOIN", "=TEXTJOIN(\", \", TRUE, A2:A10)", "Join non-empty cells cleanly"),
            ("LET", "=LET(x, SUM(A1:A10), IF(x>0, x, 0))", "Name intermediate calculations"),
            ("IFS", "=IFS(A1>=90,\"A\", A1>=80,\"B\", TRUE,\"C\")", "Clean multi-branch condition"),
            ("SUMIFS", "=SUMIFS(C:C, A:A, \"East\", B:B, \">100\")", "Conditional multi-criteria sum"),
        ];
        let is_mac = cfg!(target_os = "macos");
        let mod_key = if is_mac { "⌘" } else { "Ctrl+" };
        let font_pairs = [
            ("Calibri", "Carlito", "Word / Excel default sans"),
            ("Cambria", "Caladea", "Word heading & body serif"),
            ("Arial", "Liberation Sans", "Cross-platform neo-grotesque"),
            ("Times New Roman", "Liberation Serif", "Academic & legal serif"),
            ("Courier New", "Liberation Mono", "Fixed-width monospace"),
            ("Segoe UI", "Inter / Noto Sans", "Modern UI fallback"),
        ];
        let shortcuts = [
            (format!("{mod_key}D"), "New blank document"),
            (format!("{mod_key}E"), "New blank spreadsheet"),
            (format!("{mod_key}P"), "New presentation (Start) / Print (Doc)"),
            (format!("{mod_key}O"), "Open file locally"),
            (format!("{mod_key}K"), "Open Command Palette"),
            (format!("{mod_key}Shift+R"), "Rivo Repair & Normalize"),
            (format!("{mod_key}Shift+P"), "Send-Safe Preflight Check"),
            (format!("{mod_key}S"), "Atomic safe save"),
        ];
        let os_label = std::env::consts::OS;
        let arch_label = std::env::consts::ARCH;
        let theme_label = match current_variant() {
            ThemeVariant::Light => "Swiss Light",
            ThemeVariant::Dark => "Obsidian Dark",
            ThemeVariant::Graphite => "Graphite Studio",
        };

        v_flex()
            .w_full()
            .gap(px(16.))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(14.))
                    .items_start()
                    .flex_wrap()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(280.))
                            .p(px(16.))
                            .gap(px(10.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(c(st.border))
                            .bg(c(st.card))
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .items_center()
                                    .child(Icon::new(Material("swap_horiz")).size(px(18.)).text_color(c(st.accent)))
                                    .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Cross-OS Metric Font Map")),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .gap(px(6.))
                                    .children(font_pairs.iter().map(|(from, to, note)| {
                                        h_flex()
                                            .w_full()
                                            .gap(px(8.))
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                h_flex()
                                                    .gap(px(6.))
                                                    .items_center()
                                                    .child(div().text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(c(st.text)).child(*from))
                                                    .child(div().text_size(px(11.)).text_color(c(st.muted)).child("→"))
                                                    .child(
                                                        div()
                                                            .px(px(6.))
                                                            .py(px(1.5))
                                                            .rounded(px(4.))
                                                            .bg(st.accent_soft)
                                                            .text_size(px(10.5))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(c(st.accent))
                                                            .child(*to),
                                                    ),
                                            )
                                            .child(div().text_size(px(10.5)).text_color(c(st.muted)).truncate().child(*note))
                                    })),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(260.))
                            .p(px(16.))
                            .gap(px(10.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(c(st.border))
                            .bg(c(st.card))
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .items_center()
                                    .child(Icon::new(Material("keyboard")).size(px(18.)).text_color(c(st.accent)))
                                    .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Keyboard Shortcuts")),
                            )
                            .child(
                                v_flex()
                                    .w_full()
                                    .gap(px(6.))
                                    .children(shortcuts.into_iter().map(|(k, desc)| {
                                        h_flex()
                                            .w_full()
                                            .justify_between()
                                            .items_center()
                                            .gap(px(10.))
                                            .child(div().text_size(px(11.5)).text_color(c(st.muted)).truncate().child(desc))
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .px(px(6.))
                                                    .py(px(2.))
                                                    .rounded(px(4.))
                                                    .bg(c(st.card_subtle))
                                                    .border_1()
                                                    .border_color(c(st.border))
                                                    .text_size(px(10.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(c(st.text))
                                                    .child(k),
                                            )
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .p(px(16.))
                    .gap(px(10.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(Icon::new(Material("functions")).size(px(18.)).text_color(c(st.accent)))
                            .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Quick Formula Library"))
                            .child(div().text_size(px(11.)).text_color(c(st.muted)).child("Click any row to copy ready-to-paste Excel/Rivo formula")),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(4.))
                            .children(formulas.into_iter().enumerate().map(|(idx, (name, expr, desc))| {
                                let copy_expr = expr.to_string();
                                let fn_name = name;
                                h_flex()
                                    .id(SharedString::from(format!("tool-formula-{idx}")))
                                    .w_full()
                                    .px(px(10.))
                                    .py(px(7.))
                                    .gap(px(10.))
                                    .items_center()
                                    .justify_between()
                                    .rounded(px(7.))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(c(st.card_hover)))
                                    .active(move |s| s.bg(st.accent_soft))
                                    .child(
                                        h_flex()
                                            .gap(px(10.))
                                            .items_center()
                                            .flex_1()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .w(px(76.))
                                                    .flex_none()
                                                    .px(px(6.))
                                                    .py(px(2.))
                                                    .rounded(px(4.))
                                                    .bg(st.accent_soft)
                                                    .text_size(px(10.))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(c(st.accent))
                                                    .child(name),
                                            )
                                            .child(div().flex_1().min_w_0().text_size(px(11.)).text_color(c(st.text)).truncate().child(expr)),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_none()
                                            .gap(px(8.))
                                            .items_center()
                                            .child(div().text_size(px(10.5)).text_color(c(st.muted)).child(desc))
                                            .child(Icon::new(Material("content_copy")).size(px(13.)).text_color(c(st.accent))),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(copy_expr.clone()));
                                        this.show_toast(format!("Copied {fn_name} formula"), cx);
                                    }))
                            })),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .px(px(16.))
                    .py(px(12.))
                    .gap(px(16.))
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(c(st.border))
                    .bg(c(st.card_subtle))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(Icon::new(Material("check_circle")).size(px(15.)).text_color(c(st.accent)))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(c(st.muted))
                                    .child(format!("RivoOffice v{} · {os_label}/{arch_label} · Theme: {theme_label} · Local-only processing", env!("RIVO_VERSION"))),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(st.accent))
                            .child("GPL-3.0 · Zero Telemetry"),
                    ),
            )
    }

    /// Recent Files card with live format filter pills, pinned files, clear history, and an inviting empty state.
    #[cfg(not(target_family = "wasm"))]
    fn pinned_paths() -> std::collections::HashSet<String> {
        crate::settings::get(PINNED_KEY)
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    }

    #[cfg(not(target_family = "wasm"))]
    fn toggle_pin(path: &std::path::Path) {
        let mut pinned = Self::pinned_paths();
        let key = path.to_string_lossy().into_owned();
        if !pinned.remove(&key) {
            pinned.insert(key);
        }
        let mut sorted: Vec<String> = pinned.into_iter().collect();
        sorted.sort();
        crate::settings::set(PINNED_KEY, &sorted.join("\n"));
    }

    #[cfg(not(target_family = "wasm"))]
    fn render_recent_card(&self, st: StartTheme, compact_height: bool, cx: &mut Context<Self>) -> Div {
        self.check_recent_exists(cx);
        let filter = self.start_recent_filter;
        let pinned = Self::pinned_paths();
        let make_filter = |id: &'static str, label: &'static str, idx: u8, cx: &mut Context<Self>| {
            filter_pill(id, label, filter == idx, st).on_click(cx.listener(move |this, _, _, cx| {
                this.start_recent_filter = idx;
                this.recent_scroll.set_offset(Point::default());
                cx.notify();
            }))
        };

        let mut filtered: Vec<(usize, &std::path::PathBuf, bool)> = self
            .recent_files
            .iter()
            .enumerate()
            .filter(|(_, path)| filter == 0 || file_badge_meta(path).2 == filter)
            .map(|(idx, path)| {
                let is_pinned = pinned.contains(path.to_string_lossy().as_ref());
                (idx, path, is_pinned)
            })
            .collect();
        // Float pinned documents to the top while preserving recency order inside each group.
        filtered.sort_by_key(|(_, _, is_pinned)| !*is_pinned);
        let count = filtered.len();
        let has_any = !self.recent_files.is_empty();

        let rows: Vec<AnyElement> = filtered
            .into_iter()
            .map(|(index, path, is_pinned)| {
                let name: SharedString = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.to_string_lossy().into_owned())
                    .into();
                let dir: SharedString = if crate::working_copy::is_copy_path(path, crate::mobile_os::is_mobile_os()) {
                    SharedString::default()
                } else {
                    path.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default().into()
                };
                let exists = self.recent_exists.get(path).copied().unwrap_or(true);
                let (badge, badge_color, _) = file_badge_meta(path);
                let path_open = path.clone();
                let path_pin = path.clone();
                let entries = self.recent_file_actions(path.clone());
                let context_entries = entries.clone();

                h_flex()
                    .id(("recent-file", index))
                    .flex_shrink_0()
                    .w_full()
                    .h(px(RECENT_ROW_HEIGHT))
                    .px(px(14.))
                    .gap(px(10.))
                    .group("row-actions")
                    .items_center()
                    .border_b_1()
                    .border_color(c(st.border))
                    .cursor_pointer()
                    .hover(move |s| s.bg(c(st.card_hover)))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |e, event: &MouseDownEvent, w, cx| {
                            cx.stop_propagation();
                            e.open_hyperlink_context(event.position, context_entries.clone(), w, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| this.open_path_or_raise(path_open.clone(), window, cx)))
                    .child(
                        div()
                            .w(px(40.))
                            .h(px(26.))
                            .flex_none()
                            .rounded(px(6.))
                            .bg(ca(badge_color, if st.dark { 0.22 } else { 0.12 }))
                            .border_1()
                            .border_color(ca(badge_color, 0.28))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(if exists { badge_color } else { st.muted }))
                            .child(badge),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.))
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .items_center()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(c(if exists { st.text } else { st.muted }))
                                            .truncate()
                                            .child(name),
                                    )
                                    .when(is_pinned, |d| {
                                        d.child(
                                            div()
                                                .flex_none()
                                                .px(px(5.))
                                                .py(px(1.))
                                                .rounded(px(4.))
                                                .bg(ca(0xd97706, if st.dark { 0.22 } else { 0.12 }))
                                                .text_size(px(9.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(c(0xd97706))
                                                .child("PINNED"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(c(st.muted))
                                    .truncate()
                                    .child(if !exists && crate::mobile_os::is_mobile_os() {
                                        crate::i18n::text("shell.open-original-unreadable")
                                    } else {
                                        dir
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id(("recent-pin", index))
                            .size(px(26.))
                            .flex_none()
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(ca(0xd97706, 0.14)))
                            .tooltip(move |window, cx| {
                                let label = if is_pinned { "Unpin document" } else { "Pin to top" };
                                gpui_kit::component::tooltip::Tooltip::new(label).build(window, cx)
                            })
                            .child(
                                Icon::new(Material("star"))
                                    .size(px(15.))
                                    .text_color(c(if is_pinned { 0xf59e0b } else { st.muted })),
                            )
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.stop_propagation();
                                Self::toggle_pin(&path_pin);
                                cx.notify();
                            })),
                    )
                    .child(crate::chrome::hover_row_actions(index, entries, &cx.weak_entity()))
                    .into_any_element()
            })
            .collect();

        let empty = rows.is_empty();
        let list_height = if compact_height { 290. } else { 320. };

        v_flex()
            .flex_1()
            .min_w(px(280.))
            .rounded(px(12.))
            .border_1()
            .border_color(c(st.border))
            .bg(c(st.card))
            .shadow_sm()
            .overflow_hidden()
            .children(pane_probe("start-recent"))
            .child(
                h_flex()
                    .w_full()
                    .px(px(14.))
                    .py(px(11.))
                    .gap(px(10.))
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .border_b_1()
                    .border_color(c(st.border))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(Icon::new(Material("schedule")).size(px(16.)).text_color(c(st.accent)))
                            .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Recent Files"))
                            .child(
                                div()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .rounded_full()
                                    .bg(c(st.card_subtle))
                                    .border_1()
                                    .border_color(c(st.border))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c(st.muted))
                                    .child(format!("{count}")),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap(px(5.))
                            .flex_wrap()
                            .items_center()
                            .child(make_filter("recent-filter-all", "All", 0, cx))
                            .child(make_filter("recent-filter-docs", "Docs", 1, cx))
                            .child(make_filter("recent-filter-sheets", "Sheets", 2, cx))
                            .child(make_filter("recent-filter-slides", "Slides", 3, cx))
                            .child(make_filter("recent-filter-diagrams", "Diagrams", 4, cx))
                            .when(has_any, |d| {
                                d.child(
                                    h_flex()
                                        .id("recent-clear-all")
                                        .ml(px(4.))
                                        .px(px(8.))
                                        .py(px(4.))
                                        .gap(px(4.))
                                        .items_center()
                                        .rounded(px(6.))
                                        .cursor_pointer()
                                        .text_size(px(11.))
                                        .text_color(c(st.muted))
                                        .hover(move |s| s.bg(c(st.card_hover)).text_color(c(st.text)))
                                        .child(Icon::new(Material("delete_sweep")).size(px(14.)).text_color(c(st.muted)))
                                        .child("Clear")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.recent_files = crate::recent_files::clear();
                                            crate::app::set_app_menus(cx);
                                            cx.notify();
                                        })),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(list_height))
                    .overflow_hidden()
                    .child(
                        div()
                            .id("recent-files-scroll")
                            .size_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&self.recent_scroll)
                            .when(empty, |d| {
                                d.child(
                                    v_flex()
                                        .size_full()
                                        .items_center()
                                        .justify_center()
                                        .px(px(24.))
                                        .gap(px(10.))
                                        .child(
                                            div()
                                                .size(px(46.))
                                                .rounded(px(12.))
                                                .bg(c(st.card_subtle))
                                                .border_1()
                                                .border_color(c(st.border))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(Icon::new(Material("folder_open")).size(px(22.)).text_color(c(st.muted))),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(c(st.text))
                                                .child(if filter == 0 {
                                                    "No recent documents yet"
                                                } else {
                                                    "No matching recent files"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .max_w(px(320.))
                                                .text_center()
                                                .text_size(px(12.))
                                                .line_height(px(17.))
                                                .text_color(c(st.muted))
                                                .child("Documents you create or open will appear here for one-click access."),
                                        )
                                        .child(
                                            h_flex()
                                                .pt(px(4.))
                                                .gap(px(10.))
                                                .child(
                                                    h_flex()
                                                        .id("recent-empty-open")
                                                        .px(px(14.))
                                                        .py(px(7.))
                                                        .gap(px(6.))
                                                        .items_center()
                                                        .rounded(px(7.))
                                                        .bg(c(EMERALD_DARK))
                                                        .text_color(c(0xffffff))
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .cursor_pointer()
                                                        .hover(|s| s.bg(c(0x047857)))
                                                        .child("Open a file")
                                                        .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx))),
                                                )
                                                .child(
                                                    h_flex()
                                                        .id("recent-empty-templates")
                                                        .px(px(14.))
                                                        .py(px(7.))
                                                        .gap(px(6.))
                                                        .items_center()
                                                        .rounded(px(7.))
                                                        .border_1()
                                                        .border_color(c(st.border_strong))
                                                        .bg(c(st.card_subtle))
                                                        .text_color(c(st.text))
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .cursor_pointer()
                                                        .hover(move |s| s.bg(c(st.card_hover)))
                                                        .child("Browse templates")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.start_tab = 1;
                                                            this.start_content_scroll.set_offset(Point::default());
                                                            cx.notify();
                                                        })),
                                                ),
                                        ),
                                )
                            })
                            .children(rows)
                            .with_animation(
                                SharedString::from(format!("start-recent-filter-anim-{filter}")),
                                Animation::new(std::time::Duration::from_millis(crate::chrome::motion::FILTER_TRANSITION_MS))
                                    .with_easing(crate::chrome::motion::ease_out_cubic),
                                |el, t| el.opacity(0.35 + 0.65 * t).pt(px((1.0 - t) * 5.0)),
                            ),
                    )
                    .vertical_scrollbar(&self.recent_scroll),
            )
    }

    /// WebAssembly build has no local recent file paths; show a clean browser workspace card instead.
    #[cfg(target_family = "wasm")]
    fn render_recent_card(&self, st: StartTheme, _compact_height: bool, cx: &mut Context<Self>) -> Div {
        v_flex()
            .flex_1()
            .min_w(px(360.))
            .p(px(24.))
            .gap(px(10.))
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .border_1()
            .border_color(c(st.border))
            .bg(c(st.card))
            .shadow_sm()
            .child(Icon::new(Material("folder_open")).size(px(24.)).text_color(c(st.accent)))
            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(c(st.text)).child("Open a Local File in Your Browser"))
            .child(div().max_w(px(340.)).text_center().text_size(px(12.)).text_color(c(st.muted)).child("Everything runs client-side in WebAssembly — your documents never leave your device."))
            .child(
                div()
                    .id("wasm-open-btn")
                    .mt(px(4.))
                    .px(px(16.))
                    .py(px(8.))
                    .rounded(px(7.))
                    .bg(c(EMERALD_DARK))
                    .text_color(c(0xffffff))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child("Select File")
                    .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx))),
            )
    }

    /// Narrow / mobile layout (< 720 px) preserving all existing probe IDs.
    fn render_start_view_narrow(&self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let st = StartTheme::current();
        let open = h_flex()
            .id("start-open")
            .h(px(NARROW_OPEN_ROW))
            .w_full()
            .px(px(14.))
            .gap(px(8.))
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .bg(c(EMERALD_DARK))
            .text_color(c(0xffffff))
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .child(Icon::new(Material("folder_open")).size(px(18.)).text_color(c(0xffffff)))
            .child("Open File")
            .on_click(cx.listener(|this, _, window, cx| this.open_file(&Open, window, cx)));
        #[cfg(any(all(feature = "scenarios", any(target_os = "macos", target_os = "linux", windows)), all(feature = "web-test", target_family = "wasm")))]
        let open = crate::scenario::button_probe::observe_control(open, "start-open".into());

        let new_files = h_flex()
            .id("start-new-row")
            .w_full()
            .gap(px(10.))
            .overflow_x_scroll()
            .track_scroll(&self.start_new_scroll)
            .children(
                crate::format::creatable_infos()
                    .into_iter()
                    .map(|(kind, info)| self.render_blank_card(kind, info.extension, st, cx)),
            );
        #[cfg(any(all(feature = "scenarios", any(target_os = "macos", target_os = "linux", windows)), all(feature = "web-test", target_family = "wasm")))]
        let new_files = new_files.child(crate::scenario::button_probe::probe_child("start-new-row"));

        let top = h_flex()
            .w_full()
            .flex_none()
            .px(px(16.))
            .pt(px(NARROW_TOP))
            .pb(px(NARROW_GAP))
            .justify_between()
            .items_center()
            .child(
                h_flex()
                    .id("start-app-logo")
                    .gap(px(10.))
                    .items_center()
                    .child(
                        div()
                            .size(px(32.))
                            .rounded(px(8.))
                            .overflow_hidden()
                            .flex_none()
                            .child(img(crate::chrome::app_logo_for_height(32.)).size_full()), // body-picture-ok: app icon mark
                    )
                    .child(
                        v_flex()
                            .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).text_color(c(st.text)).child("RivoOffice"))
                            .child(
                                div()
                                    .id("start-version")
                                    .text_size(px(11.))
                                    .text_color(c(st.muted))
                                    .child(format!("v{}", env!("RIVO_VERSION"))),
                            ),
                    ),
            )
            .children(Self::update_button());

        div()
            .id("start-view")
            .key_context(crate::editor::WORKSPACE_CONTEXT)
            .track_focus(&self.focus_handle)
            .flex_1()
            .min_h_0()
            .w_full()
            .bg(c(st.canvas))
            .flex()
            .flex_col()
            .items_stretch()
            .overflow_hidden()
            .child(top)
            .child(
                div()
                    .id("start-narrow-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(16.))
                    .pb(px(NARROW_GAP))
                    .overflow_y_scroll()
                    .child(self.render_recent_card(st, true, cx)),
            )
            .child(v_flex().w_full().flex_none().px(px(16.)).pb(px(NARROW_GAP)).child(open))
            .child(
                v_flex()
                    .w_full()
                    .flex_none()
                    .px(px(16.))
                    .pb(px(14.))
                    .gap(px(8.))
                    .child(new_files)
                    .when_some(self.status.clone(), |d, status| {
                        d.child(div().text_size(px(12.)).text_color(c(st.muted)).child(status))
                    }),
            )
            .into_any_element()
    }

    /// Update pill displayed when a newer desktop release is available.
    #[cfg(not(target_family = "wasm"))]
    fn update_button() -> Option<impl IntoElement> {
        let ver = crate::update::available_version()?;
        Some(
            h_flex()
                .id("start-update")
                .px(px(12.))
                .h(px(32.))
                .gap(px(6.))
                .items_center()
                .rounded_full()
                .border_1()
                .border_color(ca(EMERALD, 0.45))
                .bg(ca(EMERALD, 0.10))
                .text_color(c(EMERALD_DARK))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .hover(|s| s.bg(ca(EMERALD, 0.18)))
                .child(Icon::new(Material("download")).size(px(14.)).text_color(c(EMERALD_DARK)))
                .child(format!("Update v{ver}"))
                .on_click(|_, _, cx| crate::update::offer_again(cx)),
        )
    }

    #[cfg(target_family = "wasm")]
    fn update_button() -> Option<Div> {
        None
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn recent_file_actions(&self, path: std::path::PathBuf) -> Vec<crate::chrome::MenuEntry> {
        vec![crate::chrome::MenuItem::tr("start.recent.remove")
            .icon("delete")
            .on(move |e, _, cx| {
                e.recent_files = crate::recent_files::remove(&path);
                crate::app::set_app_menus(cx);
                cx.notify();
            })
            .into()]
    }

    #[cfg(not(target_family = "wasm"))]
    fn check_recent_exists(&self, cx: &mut Context<Self>) {
        if self.recent_checking.get() {
            return;
        }
        let unknown: Vec<std::path::PathBuf> = self
            .recent_files
            .iter()
            .filter(|p| !self.recent_exists.contains_key(*p))
            .cloned()
            .collect();
        if unknown.is_empty() {
            return;
        }
        self.recent_checking.set(true);
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    unknown
                        .into_iter()
                        .map(|p| {
                            let e = crate::working_copy::available(&p);
                            (p, e)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                this.recent_checking.set(false);
                this.recent_exists.extend(found);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
