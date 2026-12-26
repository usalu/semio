# Row 19 HELP — ccy, 2026-12-26

Mirrors: `/Users/ueli/.frz/help-base` (unchanged copies) and `/Users/ueli/.frz/help-new` (edited and new). **Nothing was compiled, type-checked, run or tested. No patch built.** Every test below is **not run**.

## What existed

- "?" (`ui.shortcuts.open`, shift+?) and the command "Keyboard Shortcuts" (`os.showShortcuts`) open Settings ▸ Keybindings in both shells: a searchable list of manifest shortcut rows (`🛂️manifest/⌨️shortcuts`) plus shell rows, with remapping.
- Only controls with keys; no descriptions, no places, no pages, no F1.
- Every action and command already has `semantics.description`; BIM's command table requires one per row. So no second list was needed.

## What was added (same tab, same list)

- `🛂️manifest/📖️help` (Rust + TS twin): commands derived from the manifest with description and places (menu, tool panel, command list, keyboard only); search also matches description and place; pages with `{command}`, `{key:command}`, `{window:kind}` filled from the manifest and the current keys; `help_gaps` (missing description, missing place, unknown reference).
- `AppDefinition.help: Option<HelpDefinition>` + builder `.help()`. Without it the list, keys and commands are as before.
- With it: commands without keys appear as rows, each command has a "what and where" row, the pages come first, `F1` (`ui.help.open`, remappable, listed) and command `os.showHelp` ("Help"/"Hilfe") open the tab with an empty search. F1 also works inside text fields and calls `preventDefault` in React.
- Descriptions for framework actions that had none: select all, clear selection, selection mode, granularity, export/import document, save/open file (all apps).
- BIM: `✏️editor/📖️help` — "First steps"/"Erste Schritte": walls, door, storey, 3D, sheet, export.

## Behaviour to know

- **wgpu in the browser:** `🎮️input-wire` now calls `preventDefault` for F1 on the canvas for **every** plugin, because the page does not know the app. So a plugin without help no longer gets browser help there (focused accessible controls already swallowed it before). Gating it needs a new worker-to-page flag.
- Opening help reveals the panel tab; focus is not moved to the search field.
- Listed: app and mode commands and app/window actions. Input gestures are left out. Plugin-scope and `os.*` commands keep their previous key-only rows.
- Command keys in the list follow user remaps; place names use the menu names, not the tool panel section names.

## Laws (not run)

- `📖️help/🧪️tests/🧫️fixtures/🔣️.json` with `🧪️tests/🦀️.rs` and `🧪️tests/🟦️.ts` (two independent implementations, hand-written expectations). No third-party oracle: the output is our own composition of our own manifest.
- BIM `✏️editor/🧪️tests/📖️help/🦀️.rs`: every non-pointer id of `BIM_TOOL_IDS` is listed, `help_gaps` is empty, six steps. If a framework-injected action still lacks a description, this is where it shows.
- To check when running: descriptor byte or size fixtures may move (new field for BIM, new descriptions everywhere); the schema projection check for `AppDefinition`.

## Files

New (help-new only):
- `🧰️framework/🔨️modules/🛂️manifest/📖️help/{🦀️.rs, 🟦️.ts, 🧪️tests/{🦀️.rs, 🟦️.ts, 🧫️fixtures/🔣️.json}}`
- `…/🏙️bim/…/✏️editor/📖️help/🦀️.rs`, `…/✏️editor/🧪️tests/📖️help/🦀️.rs`

Changed, framework manifest and builder:
- `🛂️manifest/🧱️app-surface/{🦀️.rs, 🧬️app-definition, 🕹️interaction-window-bodies}`
- `🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions`, `🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`, `🧬️schema/📽️projection/🧾️rows-a-h`
- `🔌️plugin/🏗️builder/🧩️app/{🦀️.rs, 🏗️try-build-definition, 🧱️builder-identity-and-modes, 🎭️surface}`

Changed, shells:
- wgpu `📥️staging/{🕹️input/⚙️settings-and-dock-persistence, 🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard, 📄️docs/🧰️window-actions-and-commands, 🔀️actions/🧰️window-actions-and-commands}`, `🎯️targets/🧊️wgpu/🎮️input-wire`
- React `🏛️ShellHost/🎨️theme-driver-settings/🎨️theme-and-driver-state`, `🛠️ShellHelpers/🎛️command-registry`, `📌️ChromePanels/{⚙️settings-general, ⌨️settings-keybindings, 🧪️tests/🧩️component}`

Changed, BIM: `✏️editor/🦀️.rs`, `✏️editor/📋️manifest/🦀️.rs`.

Changed, only `help: None` in `AppDefinition` literals: `🛂️manifest/🧪️tests/🧰️testkit`, `🖥️platform/🧪️tests/🔬️unit`, `🔌️plugin/🖥️host/🧪️tests/🔬️app-router`, `🌉️mcp/🧪️tests/🧱️source-builders`, `🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/📚️fixtures-and-parity-builders`, `🛰️Dock/🧪️tests/{🪟️app-mode-layouts, 🔬️wgpu-unit/🧰️dock-fixtures-and-sample-app, 🔬️wgpu-shell-bound}`, `🎯️targets/🧊️wgpu/🧰️fixtures/🐚️shell`, `🖥️host/🗂️registry`, `🖥️host/🧪️tests/{🔬️host-unit/🧰️host-fixtures, 🔬️host-unit/🛟️rollback-contributions-and-recovery, 🔬️host-unit/🔌️plugin-registry-and-hot-swap, 🔬️registry-unit}`.

No Cargo or lock changes (no new dependency edge). Crate sizes by reading stay well under the limits.

Scratch note: the shared session scratchpad already held other `e1.py`–`e3.py`/`.json`; this task overwrote those names before moving to `scratchpad/help1226/`.

## Second reading (2026-12-26)

By reading only. **Nothing compiled, type-checked or run; every law below is not run.**

### Fixed in help-new
- **Focus, React:** `showShortcutOverview` (`?`, menu commands, F1) focuses the search box once it mounts and gives focus back when the panel leaves the document with focus nowhere else (Escape or close). New `focusFieldWhileOpenV1` in `🎯️focus-return`, `SHORTCUT_SEARCH_INPUT_ID` in the command registry. Applies to apps without help too.
- **Focus, wgpu:** the same three openers now call `request_shortcut_search_focus` (reuses the pending action-line focus). That resolver now matches the node key with `projected_key_is`, so a surface-qualified search field is found.
- **F1 in the wgpu browser:** new flag, shell → frame → page: `publish_host_help_key` (app has help and its chord contains `f1`, so a remap releases F1) → `OsHost::host_help_key` → `BrowserTickOutput.help_key` (`helpKey`; schema, fixture, native test) → frame-worker → transport → `browser-host` → `wireBrowserKeyboard(…, helpKey)`, default `false`. Without help the canvas behaves as before. One new law for both cases in `⌨️browser-keyboard-scope` (mirrored).

### Read, no further defect found
- `AppDefinition` literals in `🧰️framework` and `✏️s/🔌️plugins`: each carries `help`, or uses `..app`.
- No new crate or lock edge found by reading; crate dependencies of the edited staging files were not opened beyond names already used there.

### Still open
- **wgpu Escape:** I found no Escape arm that closes a dock panel in that shell, so there is no close to return focus from. Escape there acts on the field only. Adding panel-close-on-Escape is a shell-wide behaviour change and was not made.
- Not checked by running: that the wgpu search field is focusable in the presented projection within 1 s; that React's `Input` puts `id` on the DOM input.
- The focus behaviour has no law of its own.
- Generated browser bundles (`🤖️generated`) need their normal build to pick up the TS changes.
