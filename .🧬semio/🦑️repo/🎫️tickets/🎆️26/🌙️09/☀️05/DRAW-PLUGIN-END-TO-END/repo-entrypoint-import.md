# Repository Entrypoint Import

The failed install captured source under `/Users/ueli/.lv/o/3f08/c/54ceb2f79472`. Its `direct-tool-declarations/🦀️.rs` declares `extract` and `document` but not `command`; the captured entrypoint imports `tool_declarations::command`.

The current shared-worktree entrypoint resolves that same module, and its current source already declares `#[path = "⌨️command/🦀️.rs"] pub mod command;`. The command module defines `ScanError` and the functions the entrypoint imports. The install log contains no other entrypoint diagnostic. No source edit is appropriate; a fresh capture is needed to verify the current source.
