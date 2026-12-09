# Tool shortcuts, native WGPU shell

Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/` (MODULES).

## Changes
- Resolver: `MODULES/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧰️window-actions-and-commands/🦀️.rs:107` `resolve_tool_shortcut_id_v1(tools, action, modifiers, focus_blocks_key)`. It returns the first declared tool whose comma-separated `keys` chord matches exactly, through `key_event_matches_chord`, and returns `None` while focus blocks. Re-exported by the shell-docs crate.
- Routing: `.../📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:~542`, in `handle_keyboard_async`, inside the `idle` gate (no text field, overlay, sync card or dock drag). It runs after the Escape deactivate rung and before `match_app_keybinding`. It takes the active mode (`view_state.active_mode_id`, else `default_mode_id`), calls `resolve_mode_tools`, and dispatches `setActiveTool { toolId }`. The shell's own `setActiveTool` handler already toggles the tool off when the same tool is pressed again, as React does. A focused button or grid cell (the accessibility ring) does not block it, because only `input.focused_id`, the editable-field focus, feeds `idle`.
- Builder: `MODULES/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs:~262`. The loop that compiled each `ToolDefinition.keys` into a global, deduplicated `setActiveTool` app keybinding is removed. The `setActiveTool` action injection (line 192) stays.
- Consumer check: React's generic loop already skips `setActiveTool` bindings. The only other native readers of `app.keybindings` are the generic matcher, the context-menu shortcut hint map, the settings keybinding table and the MCP catalog. None needs tool bindings. The puzzle and other app tests dispatch `setActiveTool` directly. No Rust test other than the builder test below asserted the binding.
- Builder test updated: `MODULES/🔌️plugin/🧪️tests/🔬️app-app-builder/📋️clipboard-history-panel-actions-and-tools/🦀️.rs:~138`. It is renamed `declaring_tools_injects_set_active_tool_action_without_app_wide_keybindings` and asserts that no `setActiveTool` keybinding exists and that the tool still carries `keys`.
- Rust test: `MODULES/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📄️shell-docs/🧪️tests/🦀️.rs:22` (`mode_tool_shortcuts_follow_the_language_neutral_fixture`) and `:40` (`tool_shortcut_chords_agree_with_an_independent_reference_matcher`). Both `include_str!` the shared `🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json`. Cases map the fixture focus to blocked (`input`, `textarea`, `contenteditable`, `textbox`, `combobox`, and `isComposing`) or not (`none`, `button`, `gridcell`). The chord rows use `mod` mapped to the host accelerator (meta on Apple, ctrl elsewhere) and an inline reference matcher.
- Scripts: `TICKET/builder-cargo.sh` (builder test crate) and `TICKET/shell-cargo.sh` (shell-docs manifest, `CARGO_TARGET_DIR=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-shell`, run through `resource-guard.sh`).

## Test output
`TICKET/shell-cargo.sh test --lib tool_shortcut` (shell-docs crate), after the `tool-machine` fix landed and after adding the missing `use crate::{key_event_matches_chord, resolve_tool_shortcut_id_v1};` to the new test module:
```
test tests::tool_shortcut_chords_agree_with_an_independent_reference_matcher ... ok
test tests::mode_tool_shortcuts_follow_the_language_neutral_fixture ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s

EXIT 0
```
(Earlier attempts failed on unrelated `tool-machine` and then on my missing test imports; fixed.) Log: `TICKET/🗑️generated/shell-docs-test.txt`.

Builder test, `TICKET/builder-cargo.sh test --lib set_active_tool` (crate `semio-plugin-tests-02`, log `TICKET/🗑️generated/builder-test.txt`):
```
test app_builder_tests_host::app_builder_tests::declaring_tools_injects_set_active_tool_action_without_app_wide_keybindings ... ok
test app_builder_tests_host::app_builder_tests::no_tools_means_no_set_active_tool_action ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 88 filtered out; finished in 0.00s

EXIT 0
```

## Risks to check on first compile
- `key_event_matches_chord` treats `Space(_)` as `space` and `Char` case-insensitively. `resolve_mode_tools` is exported as `semio_framework::resolve_mode_tools`.
- The `action_args_json!` macro is used as in the Escape rung beside it.
