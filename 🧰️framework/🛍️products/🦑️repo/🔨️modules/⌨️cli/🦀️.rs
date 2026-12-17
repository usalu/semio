//! 🧭️ The repo command line and the production repository behind the repo MCP server: `repo_cli`
//! is the `repo` binary's verb tree, `mcp_verb` the repository the explicit `repo mcp` stdio server and
//! the `mcp` verb both serve. Neither links a terminal user interface. The event stream, the command
//! framework, the tree source, the verbs and the MCP repository are producer crates; this crate keeps the
//! declared command tree and the process entry.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🐹️go/🐹️.go

#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute, windows_by_handle))]

//#region 🧭️RepoCli

/// 💻️ The repo command line: the event stream, its three renderers, the declared command tree and
/// one handler per verb, each a thin front for the domain crate that owns the aggregate. Twin of the
/// Go `cli` package.
///
/// @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🐹️go/🐹️.go
#[path = "🧭️repo-cli/🦀️.rs"]
pub mod repo_cli;

//#endregion 🧭️RepoCli

/// 🔓️ Raises the soft open file limit at the earliest start of the process.
///
/// @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🔓️open-files/🔣️policy.json
#[path = "🔓️open-files/🦀️.rs"]
pub mod open_files;

//#region 🔌️McpVerb

/// 🔌️ The production repository the repo MCP server serves: every tool reaches the domain owner the
/// matching verb reaches, every resource reads through the repository's GraphQL surface.
///
/// @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🦀️.rs
pub use semio_framework_repo_cli_mcp_verb as mcp_verb;

//#endregion 🔌️McpVerb
