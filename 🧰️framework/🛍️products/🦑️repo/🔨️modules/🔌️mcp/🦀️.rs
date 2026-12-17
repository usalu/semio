//#region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

//! 🔌️ The repo Model Context Protocol server: the bounded JSON-RPC contract, the hash-chained event
//! log, the line-delimited stdio transport, the session state machine, request routing and the
//! repository tool/resource/prompt surface. Domain behaviour lives behind [`Repository`]; this crate
//! owns the wire and nothing else. The contract it implements is
//! `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧬️schema/🔣️.json`.

//#endregion 🧲️Header

#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute))]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

//#region 🔖️Children

pub use semio_framework_repo_mcp_wire::*;

#[path = "../../../../🔨️modules/🏃️process/🧬️record-schema/🦀️.rs"]
mod record_schema;

#[path = "🔐️session/🦀️.rs"]
mod session;
pub use session::*;

#[path = "⏳️tasks/🦀️.rs"]
mod tasks;

#[path = "🚦️routing/🦀️.rs"]
mod routing;
pub use routing::*;

#[path = "🗄️repository/🦀️.rs"]
mod repository;
pub use repository::*;

#[path = "🏗️build-surface/🦀️.rs"]
mod build_surface;
pub use build_surface::*;

#[path = "🧷️invocation/🦀️.rs"]
mod invocation;
pub use invocation::BuildInvocation;

#[path = "🏃️process/🦀️.rs"]
mod process;

#[path = "📍️client-roots/🦀️.rs"]
mod client_roots;

#[path = "🔨️build-runner/🦀️.rs"]
mod build_runner;
pub use build_runner::{register_build_tools, BuildActivity, BuildActivityOutcome, BuildObserver};

#[path = "🚀️entrypoint/🦀️.rs"]
mod entrypoint;
pub use entrypoint::*;

//#endregion 🔖️Children

//#region 🧪️Tests

#[cfg(test)]
#[path = "./🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/⏳️tasks/🦀️.rs"]
mod task_tests;

//#endregion 🧪️Tests
