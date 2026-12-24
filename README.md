<p align="center">
  <img src="assets/rivooffice-wordmark-light.svg" alt="RivoOffice" width="460">
</p>

<p align="center">
  <b>Fast, original Rust + GPU-accelerated office suite with universal legacy-format compatibility.</b><br>
  Created by <strong>Praneeth Reddy</strong> · Word, Excel, PowerPoint, ODF, RTF, CSV, TSV &amp; PDF — native desktop &amp; WebAssembly.
</p>

<p align="center">
  <a href="https://praneethilluru.github.io/RivoOffice/"><img src="https://img.shields.io/badge/Website-Live%20Showcase-10B981?style=flat-square" alt="Live Website"></a>
  <a href="https://github.com/praneethilluru/RivoOffice/releases"><img src="https://img.shields.io/badge/Releases-Windows%20%7C%20macOS%20%7C%20Linux-0B1014?style=flat-square" alt="Releases"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-059669?style=flat-square" alt="GPL-3.0 License"></a>
  <a href="CODE_OF_CONDUCT.md"><img src="https://img.shields.io/badge/Community-Code%20of%20Conduct-334155?style=flat-square" alt="Code of Conduct"></a>
</p>

<p align="center">
  <a href="https://praneethilluru.github.io/RivoOffice/"><b>Live Website &amp; Browser Inspector</b></a> ·
  <a href="https://github.com/praneethilluru/RivoOffice/releases"><b>Downloads</b></a> ·
  <a href="#universal-format-compatibility-engine-rivo-compat"><b>Compatibility Engine</b></a> ·
  <a href="#built-in-mcp-server-rivooffice---mcp"><b>MCP Server</b></a> ·
  <a href="CODE_OF_CONDUCT.md"><b>Code of Conduct</b></a>
</p>

---

## Website & Interactive Playground

Visit **[praneethilluru.github.io/RivoOffice](https://praneethilluru.github.io/RivoOffice/)** (auto-deployed from `site/` via `.github/workflows/pages.yml`) for:
- Animated showcase with the **Rivo Woven Prism** 3D tilt emblem, aurora backdrop, ambient particles, and **Obsidian / Graphite / Swiss Light** theme switching
- Interactive **`Ctrl+K` / `Cmd+K` Command Palette** right in the browser
- **Zero-upload Browser Compatibility Inspector** — drop any local `.docx`, `.xlsx`, `.pptx`, `.doc`, `.xls`, `.ppt`, `.rtf`, `.csv`, or `.pdf` file to inspect magic bytes, extension mismatches, macros, ZIP structure, encoding, and CSV statistics locally in memory

## Architecture

RivoOffice combines memory-safe **Rust (edition 2024)**, **GPUI** GPU-accelerated rendering (**Metal** on macOS, **DirectX** on Windows, **Vulkan** on Linux, **WebGPU** in the browser), an ECMA-376-faithful document/formula engine, and a built-in **MCP server** (`rivooffice --mcp`).

```text
crates/
├── rivo-compat/          # Pure-Rust Universal Format Compatibility Engine (zero external deps, Wasm-ready)
├── rivo-ooxml/           # Lossless OOXML ZIP/XML/CFB/encryption package layer (zero prod unwraps)
├── rivo-formats/         # DOCX, XLSX, PPTX, DOC, XLS, PPT, RTF, CSV, HWP, PDF, VSDX readers/writers
├── rivo-calc/            # High-speed Excel formula engine (500+ functions, dynamic arrays, LET/LAMBDA)
├── rivo-doc-model/       # Unified command-sourced document, workbook & presentation model
├── rivo-doc-service/     # Sandboxed document service API backing CLI & MCP tools
├── rivo-mcp/             # Built-in MCP server (stdio + loopback HTTP) with RivoOffice audit/repair tools
├── rivo-office-shell/    # Obsidian Charcoal + Alpine Emerald UI shell, themes & Command Palette
└── rivo-office-app/      # Native desktop & WebAssembly application entry point (`rivooffice`)
site/                     # Animated GitHub Pages showcase & client-side file inspector
packaging/                # Windows (.nsi/.wxs), Linux (.deb/.rpm/.tar.gz), macOS (.plist/.dmg)
```

## Universal Format Compatibility Engine (`rivo-compat`)

1. **Multi-Version OOXML Compatibility Mode Normalizer** — Inspects `word/settings.xml` (`compatibilityMode` 11/12/14/15/16), upgrades deprecated namespaces to ECMA-376 standard, removes legacy spacing quirks, detects VML shapes, and preserves originals safely.
2. **Legacy Binary Format Detection & Bridge** — Magic-byte OLE2/CFBF detection (`.doc`, `.xls`, `.ppt`, encrypted MS-OFFCRYPTO) even when renamed to `.docx`/`.xlsx`/`.pptx`, plus pure-Rust RTF extraction and local LibreOffice detection.
3. **Cross-OS Metric-Compatible Font Substitution** — Maps `Calibri → Carlito`, `Cambria → Caladea`, `Arial → Liberation Sans`, `Times New Roman → Liberation Serif`, `Courier New → Liberation Mono`, `Segoe UI / Aptos → Inter`, and major CJK/symbol fonts.
4. **Corrupt Archive & XML Auto-Repair** — Local-header ZIP recovery with ZIP-bomb ratio limits and path-traversal blocking, XML 1.0 control-char stripping, tag balancing, `[Content_Types].xml` repair, orphaned `.rels` pruning, and user-confirmed soft-lock unlocking.
5. **Spreadsheet Legacy Formula & Encoding Repair** — Repairs `_xlfn.` / `_xlfn._xlws.` prefixes (`XLOOKUP`, `LET`, `LAMBDA`, `TEXTJOIN`, `IFS`, `FILTER`, `SORT`, `UNIQUE`, etc.), strips CSE `{=...}` wrappers, detects UTF-8/BOM/UTF-16/Windows-1252/ISO-8859-1/Shift-JIS encodings, and normalizes European `;` + decimal-comma CSVs.
6. **Batch Legacy Migration Wizard** — Recursively scans folders, scores risk (`low`/`medium`/`high`/`critical`), detects VBA macros, and produces migration plans.

## Supported Formats

| Category | Formats | Notes |
|---|---|---|
| Documents | `.docx`, `.docm`, `.dotx`, `.doc`, `.rtf`, `.odt`, `.md`, `.txt`, `.html` | Full ECMA-376 editing; legacy OLE2 detection & RTF extraction |
| Spreadsheets | `.xlsx`, `.xlsm`, `.xlsb`, `.xltx`, `.xls`, `.ods`, `.csv`, `.tsv` | 500+ formulas, `_xlfn.` repair, encoding/dialect auto-repair |
| Presentations | `.pptx`, `.pptm`, `.ppsx`, `.potx`, `.ppt`, `.odp` | 187 preset geometries, themes, animations, Presenter View |
| Fixed Layout & Export | `.pdf`, `.png`, `.svg`, `.json`, `.tsv`, `.md` | Watermarked PDF presets (`DRAFT`, `CONFIDENTIAL`, `INTERNAL`) |

## Built-in MCP Server (`rivooffice --mcp`)

| Tool | Purpose |
|---|---|
| `diagnose_compatibility` | Magic-byte format detection, extension mismatch check, ZIP safety audit, macro & encoding detection |
| `repair_and_upgrade` | Non-destructive XML/compat normalization, CSV encoding/dialect repair, RTF extraction, soft-lock unlock |
| `preflight_report` | Send-Safe audit across fonts, legacy modes, revisions, comments, macros & personal metadata |
| `extract_tables_to_json` | High-speed CSV/TSV column statistics + JSON row preview |
| `batch_convert` | Recursive folder scan with risk scoring and local converter availability |
| `sanitize_metadata` | Scrub personal metadata fields and `w:rsid*` attributes atomically |

## Automated Cross-Platform Releases

Pushing a tag matching `v*` (or running the workflow manually) triggers [`.github/workflows/build-release.yml`](.github/workflows/build-release.yml), which tests `rivo-compat`, builds **Windows (`x64` & `arm64`)**, **Linux (`x86_64` AppImage / `.deb` / `.rpm` / `.tar.gz`)**, **macOS (`arm64` & `x64` `.dmg` & `.zip`)**, and **WebAssembly**, generates `.sha256` checksums, and automatically publishes them to **GitHub Releases**.

## Building Locally

```bash
# Standalone compatibility engine (zero external deps, no submodules required)
mkdir -p target/compat-check
rustc --edition 2024 --crate-type lib --crate-name rivo_compat -D warnings crates/rivo-compat/src/lib.rs -o target/compat-check/librivo_compat.rlib
rustc --edition 2024 --test crates/rivo-compat/tests/compat_suite.rs --extern rivo_compat=target/compat-check/librivo_compat.rlib -D warnings -o target/compat-check/compat_suite
./target/compat-check/compat_suite
```

Full desktop/Wasm builds:

```bash
# Windows (x64 / arm64)
cargo build --release --locked -p rivo-office-app -p rivo-mcp

# Linux (.deb / .rpm / .tar.gz / AppImage)
cargo build --release --locked -p rivo-office-app -p rivo-mcp -p rivo-appimage && bash packaging/linux/build-deb-rpm-tar.sh

# macOS (arm64 / x64)
cargo build --release --locked --target aarch64-apple-darwin -p rivo-office-app -p rivo-mcp && bash packaging/macos/build-dmg.sh arm64 aarch64-apple-darwin

# WebAssembly
rustup target add wasm32-unknown-unknown && npm ci && npm run build:ts && bash scripts/build-web.sh
```

## Contributing & Community

Please review our [Code of Conduct](CODE_OF_CONDUCT.md) before opening issues or pull requests.

## Author & License

- **Creator & Maintainer:** Praneeth Reddy
- **Repository:** [praneethilluru/RivoOffice](https://github.com/praneethilluru/RivoOffice)
- **Website:** [praneethilluru.github.io/RivoOffice](https://praneethilluru.github.io/RivoOffice/)
- **License:** GNU General Public License v3.0 (`GPL-3.0-only`) — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
