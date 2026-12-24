// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! `rivooffice-mcp`: the MCP server for Windows, where `rivooffice.exe` is a GUI program with no standard input and output. The same as `RivoOffice --mcp`.

fn main() {
    std::process::exit(rivo_mcp::run_from_args(std::env::args().skip(1), rivo_mcp::exporter_beside()));
}
