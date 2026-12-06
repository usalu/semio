# 🔎️ MCP Rebuilds 7 and 8 Broken by Half-Landed Peer Edits

| Rebuild | Error | State and Fix |
| --- | --- | --- |
| 7 | `validate_ui_dispatch_classification` not in scope in `🔌️plugin-app-impl/🦀️.rs:614` | The import is present on the live tree; it was half-landed when the snapshot was cut |
| 7 | Workspace member `🏃️process/🪪️agent-sessions/🧪️tests/🧿️companion` had no manifest | The manifest is present on the live tree |
| 8 | `serde_json` used at runtime in `🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs` (`headless_codec_budget`), but it is only a dev-dependency of `semio-os-mcp-plugin-runtime` | Read `codec-budget-classes.json` through `semio_framework_pack_json` into a `DslValue`, so no external runtime library is involved (CLAUDE.md). The test keeps `serde_json` as its third-party oracle |
| 8 | `Effect::InvokeExtension` became `#[non_exhaustive]` in `🎠️kernel/🦀️.rs`; `🔀️extension-router/🦀️.rs:68` destructured it exhaustively | Added `..` |

Restarted as MCP rebuild 9, with the GIS test chained after it.
