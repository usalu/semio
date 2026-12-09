//! 🪢️ The MCP wire: the hash-chained digest and JSON helpers, the bounded JSON-RPC protocol types and the event log every other MCP module builds on.

use std::collections::BTreeMap;
use std::sync::Mutex;

#[path = "../🔏️digest-and-json/🦀️.rs"]
mod digest_and_json;
pub use digest_and_json::*;

#[path = "../📨️protocol/🦀️.rs"]
mod protocol;
pub use protocol::*;

#[path = "../📡️event-log/🦀️.rs"]
mod event_log;
pub use event_log::*;
