// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The MCP server (GitHub issue #159, `tasks/doc/design/2026-11-17-159-mcp.md`): a thin door over `rivo-doc-service`. The protocol's versions are
//! in `protocol.rs` alone (2026-07-28 is the main one, 2025-11-25 is answered too); the tools, their arguments and their results are the catalog's.

// The MCP server is a desktop program (standard input and output, a socket, child processes): never built for the browser, so the std clock is fine here.
#![allow(clippy::disallowed_methods)]

mod cli;
mod http;
mod live_link;
mod protocol;
pub mod rivo_tools;
mod stdio;

/// The version of the app this server is of (build-version.txt).
pub const VERSION: &str = env!("RIVO_VERSION");

pub use cli::{exporter_beside, run_from_args};
pub use live_link::{Endpoint, Handler as LiveHandler, LazyLink, LinkClient, serve as serve_live_link, stop as stop_live_link};
pub use http::{HttpConfig, HttpServer, Stopper};
pub use protocol::Server;
pub use stdio::serve;
