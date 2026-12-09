# Tool shortcuts

## Gap verification
The premise "no consumer of tool.keys" is only partly true.
- Rust `try-build-definition/🦀️.rs:262-271` already compiles every `ToolDefinition.keys` into an app `Keybinding` that dispatches `setActiveTool { toolId }`. React `handleAppKeydown` and native `match_app_keybinding` (wgpu `⌨️keyboard/🦀️.rs:~540`) already consume those bindings. There is no TS reader of `tool.keys` itself.
- Real gaps in that path: (1) the bindings are app-wide, not mode-scoped, and deduplicated across ALL tools and utilities (`bound_keys`), so a key declared in two modes (or by an earlier utility) silently loses the later tool; a key of a tool outside the active mode could also arm that tool (`handleSetActiveToolAction` does not check the mode). (2) The generic guard `controlOwnsKeyboardEvent` swallows bare keys while a button, tab, tree row or grid cell holds focus, which is exactly where focus rests in a spreadsheet or after clicking a tool tab. (3) No TS test covered the tool-key path.

## Changes
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`: `toolShortcutBlockedByFocus` (editable surfaces, composition, typeahead/value widgets block; buttons, tabs, tree rows, grid cells do not) and `resolveToolShortcutIdV1` (line 137): first declared tool of the active mode whose comma-separated `keys` chord matches; exact modifier matching via `keyboardEventMatchesChord`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:102`: `handleAppKeydown` resolves the active mode's tools (`resolveModeTools`, mode = `viewState.activeModeId ?? defaultModeId`) and dispatches `SET_ACTIVE_TOOL_ACTION_ID` with `expectedGeneration` (same funnel/path as Escape and tab clicks; pressing the active tool's key toggles it off like the click). The generic binding loop now skips `setActiveTool` bindings so the mode-scoped resolver is the single owner.
- Fixture: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json` (tools with keys, modes, key events with focus context, expected tool or null, plus chord rows).
- Suite: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛠️tool-shortcuts/🟦️.ts`; registered in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (engineSuite) and as `tool-shortcuts-check` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/📜️script.ts`.

## Oracle
No key-chord library (tinykeys, hotkeys-js, is-hotkey, mousetrap) is installed in any workspace node_modules, so that oracle is skipped. The suite instead checks every chord row against an independent inline reference matcher (modifier-set comparison) in addition to `keyboardEventMatchesChord`.

## Not done / documented
- Tooltip/label hint: `PanelTabLeaf` has only `name`/`icon` (no tooltip or hint field), so no shortcut hint was added; appending to `name` would alter labels. Follow-up: add an optional `hint` to `PanelTabLeaf`.
- Native WGPU shell: it already activates tool keys through the builder-compiled bindings (`match_app_keybinding` then `setActiveTool`), so single keys work there, but with the same app-wide, non-mode-scoped, globally-deduplicated semantics. A mode-scoped mirror would change the Rust builder (stop compiling tool keys) and the wgpu keyboard rung; judged large, left as a follow-up that can consume the same JSON fixture.
- The changed .tsx was not typechecked (no installed typescript toolchain in this checkout's node_modules).

## Test run
Run with repo bun + vitest from the workspace cache (the managed `repo` runner refused: "exact managed workspace Source binding required"), react-renderer config, policy env supplied by hand:
```
✓ ../../../../🧪️tests/🛠️tool-shortcuts/🟦️.ts > 🛠️ mode tool shortcuts > chord mod+z vs {"key":"z"} 0ms
✓ ../../../../🧪️tests/🛠️tool-shortcuts/🟦️.ts > 🛠️ mode tool shortcuts > chord space vs {"key":" "} 0ms

Test Files  2 passed (2)
Tests  39 passed (39)
Start at  17:48:00
Duration  2.19s (transform 2.98s, setup 0ms, import 3.79s, tests 28ms, environment 465ms)
```
(Also ran together with the sibling `⌨️keybinding-route` suite: 2 files, 39 tests, all passed.)
