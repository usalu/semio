# Native group prerequisite suppression

Native group Load and Reload previously checked manually unloaded prerequisites only for automatic reloads. An explicit selection of A whose required B was manually unloaded could mount B and clear B's suppression even when B was outside the selected group.

Before starting detached admission, the native path now refuses a suppressed mounting candidate unless the operation explicitly selected that exact plugin. Automatic operations continue to refuse all suppressed mounts. An explicitly selected group member may be reopened; unrelated suppressed entries and already resident prerequisites do not block the operation. Existing publication and cancellation checks remain in place.

Six neutral cases cover unselected and selected prerequisites, automatic selection, unrelated suppression, resident prerequisites and explicit target reopening. Ajv validates the fixture, SQLite independently computes the decision, and the source proof verifies that the check uses actual mounting candidates before detached admission; tree-sitter parses the integrated Rust. The Rust law is `semio-renderer-wgpu-shell-actions::staged_actions__shell_actions::dispatch_action_child::plugins_chat::plugin_group_tests::native_mount_suppression_matches_portable_cases`. The native fixture and mounted workflow have not been compiled or run. Scoped `repo limits` passed.
