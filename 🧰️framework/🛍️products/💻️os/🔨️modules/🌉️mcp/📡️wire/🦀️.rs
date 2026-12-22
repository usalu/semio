//! 📡️ JSON-RPC and MCP wire types, registries, the backend port and the notification lane.

#![allow(async_fn_in_trait)]

#[path = "../🖥️ui/📋️job-registry/🦀️.rs"]
pub mod job_registry;

#[path = "../🖥️ui/📄️paged-result/🦀️.rs"]
pub mod paged_result;

#[path = "../📣️notify/🦀️.rs"]
pub mod notify;

#[path = "../🧭️protocol/🦀️.rs"]
pub mod protocol;

#[path = "../🧭️protocol/📄️tool-paging/🦀️.rs"]
pub mod tool_paging;

#[path = "../🧬️schema/📐️tool-shapes/🦀️.rs"]
pub mod tool_shapes;
