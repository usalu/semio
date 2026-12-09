# 🔎️ XLSX Audit Against the Semio Window Model

Read-only audit. No code edits, no builds. Supersedes the classifications in [xlsx-ui-inventory.md](xlsx-ui-inventory.md), which predates the refactor logged in [📓️progress.md](📓️progress.md). Several inventory findings (set-cell as Action, Details as two purposes, set-array-formula and create-array-formula as Actions) are resolved in code and are marked as such below.

Paths are relative to `XLSX` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base` unless stated. `CONTRACT` = `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract`.

Model applied: Tool = app-wide interactive, multi-window. Utility = window-specific interactive. Command = app-wide effect. Action = window-specific effect. Window option = setting of exactly one window. Window = exactly one purpose.

## 1. Item classification

| # | Id | Declared as | Should be | Reason | Fits |
| --- | --- | --- | --- | --- | --- |
| 1 | `selectCells` (tool, key `v`) | Tool | Tool | Mode-wide selection tool, applies in every grid | Yes. `XLSX/✏️editor/🎭️modes/✏️edit/🦀️.rs:26` |
| 2 | `arrayFormula` (tool, key `a`) | Tool | Tool | Mode-wide; its input line is shown only in grid windows | Yes. `edit/🦀️.rs:27`, engagement `XLSX/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs:165-166` |
| 3 | Utilities | none declared | none | No window-specific interactive tool exists | Yes (vacuously). `edit/🦀️.rs:20` `commands: []` |
| 4 | `set-cell` | Command (`in_palette(false)`, Mutation, document) | Command | Changes the workbook every grid shows; bound from each cell as its activation | Yes. `…/🪟️main/🦀️.rs:39, 48` |
| 5 | `set-array-formula` | Command | Command | Same as 4 | Yes. `…/🪟️main/🦀️.rs:49` |
| 6 | `create-array-formula` | Command | Command | Document effect; range supplied by the cell selection in the grid | Yes, with gap G4. `…/🪟️main/🦀️.rs:50`, `engagements` at `:177` |
| 7 | `add-worksheet` | Command | Command | Document effect, invoked from navigator add row | Yes. `XLSX/✏️editor/🎮️commands/workbook.rs:23-41` |
| 8 | `rename-worksheet` | Command (args `name`, `value`) | Command | Document effect, inline rename in navigator | Yes. Typed name is inherent, not a gap. `workbook.rs:28-30` |
| 9 | `move-worksheet` | Command | Command | Document effect, up and down buttons pass `position` | Yes. `workbook.rs:31-36`, controls `…/📌️worksheet-pin/🪟️windows.rs:143-148` |
| 10 | `remove-worksheet` | Command | Command | Document effect; no confirmation step | Yes. No confirmation step, which is a UX note and not a model violation. `workbook.rs:37` |
| 11 | `set-value` | Command (palette visible) | Command | Raw XML document edit from Details | Kind yes, palette exposure no (V7). `CONTRACT/✏️editing/📨️action-bridge/🦀️.rs:111-125` |
| 12 | `insert-value` | Command (palette visible) | Command | Same as 11 | Kind yes, palette no (V7). `action-bridge/🦀️.rs:111-125` |
| 13 | `remove-value` | Command (palette visible) | Command | Same as 11 | Kind yes, palette no (V7). `action-bridge/🦀️.rs:111-125` |
| 14 | `move-value` | Command (palette visible) | Command | Same as 11 | Kind yes, palette no (V7). `action-bridge/🦀️.rs:111-125` |
| 15 | `rename-key` | Command (palette visible) | Command | Same as 11 | Kind yes, palette no (V7). `action-bridge/🦀️.rs:111-125` |
| 16 | `replace-source` | Command (palette visible) | Command | Replaces the whole document from typed text | Kind yes, palette no (V7). `action-bridge/🦀️.rs:111-125` |
| 17 | `set-worksheet-pin` | Window action on the grid (`in_palette(false)`) and a retained tool | Window option | A setting of exactly one grid window; storage is WindowConfig | No (V1). `…/📌️worksheet-pin/🎛️control.rs:27-34`, `XLSX/✏️editor/🦀️.rs:348`, `:150` (strict) |
| 18 | Window option `WorksheetPinOwner` (WindowConfig, schema `stdio.xlsx.worksheet-pin`) | Window option | Window option | Writes only the addressed grid window | Yes. `📌️worksheet-pin/🎚️config.rs:173-180, 246-253` |
| 19 | Measure `xlsx-displayed-worksheet` (select; items Follow Navigator and one per sheet) | Window measure driving option 18 | Window option UI | One grid window; a select is a direct control | Yes. `📌️worksheet-pin/🎛️control.rs:36-60` |
| 20 | Window kind `framework.window.table` (grid) | Window | Window | One worksheet as a grid. The body also carries the formula input line (see V11) | Mostly. `…/🪟️main/🦀️.rs:24, 33` |
| 21 | Window kind `framework.window.tree` (navigator, `xlsx-sheets`) | Window | Window | One sheet list, but it mixes picking with lifecycle editing (V12) | Mostly. `📌️worksheet-pin/🪟️windows.rs:21-23` |
| 22 | Window kind `s.stdio.window.snapshot-details` | Window | Window | One XML tree editor. The inventory's two-purpose finding is resolved | Yes. `CONTRACT/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs:352-360` |
| 23 | Window kind `s.stdio.window.snapshot-source` | Window | Window | One raw text window with Apply and Discard | Yes as a window. Typed raw XML is gap G2. `detail-tree-and-window/🦀️.rs:362-368` |
| 24 | Interaction `worksheets` (sheet pick) | Interaction, `broadcast: false` | Tool, app-wide | The pick drives every unpinned grid, so it is app-wide | No (V2). `📌️worksheet-pin/🪟️windows.rs:182-205` (`broadcast` at `:194`) |
| 25 | Interaction `cells` | Interaction, `broadcast: true` | Window selection, or an explicit app-wide Tool | A grid's cell pick is shared by every grid on the sheet | No (V3). `XLSX/✏️editor/📋️clipboard/🦀️.rs:37-52` (`broadcast: true` at `:48`) |
| 26 | Interaction `artifact-tree` | Interaction, `broadcast: true` | Tool, app-wide | Whole-document navigation shared app-wide; no Tool declared | No (V4). `CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs:26-42` (`broadcast` at `:38`) |
| 27 | Panel Activity (`activity::panel`) | PanelTab | Not in taxonomy. Closest is app-wide status | Operation progress and cancel, app-wide | Unclassified (V5). `XLSX/✏️editor/📶️activity/🦀️.rs:10-18`, `editor/🦀️.rs:693` |
| 28 | Panel Artifact tab (`artifact-tree`) | PanelTab | Not in taxonomy. Closest is app-wide Tool host | Document entity tree | Unclassified (V6). `CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs:15-24` |
| 29 | Engagement `xlsx-array/{window}/{sheet}` (array input line) | Window engagement | Window input bound to a Command | Window-scoped input submitting app command 6 | Yes, with gap G4. `…/🪟️main/🦀️.rs:142-147` (grid `engagements` at `:156-183`) |

Total checked: 29 items (tools 2, utilities 0 (row 3), commands 13, action 1, window options 2, window kinds 4, interactions 3, panels 2, engagement 1). Declared-but-unverified items from the SDK (grid `TableWindowKit::window_kind()` default actions, navigator generated `interaction_action_definitions` names) are excluded; the SDK is not in this repo's XLSX tree, and the grid's comment at `…/🪟️main/🦀️.rs:31` states it declares no actions beyond the pin.

Resolved since the inventory (verified in code): set-cell, set-array-formula and create-array-formula are app commands (`…/🪟️main/🦀️.rs:37-55`); Details and Source are two window kinds (`editor/🦀️.rs:692`); the array input is a tool-gated engagement, not an always-on window action (`…/🪟️main/🦀️.rs:166`).

## 2. Violations

| ID | Severity | Item | Finding | Cite |
| --- | --- | --- | --- | --- |
| V7 | High | Commands 11 to 16 | Raw-XML path commands are visible in the palette (default `in_palette: true`), so typed XML paths and whole-document replacement are offered as palette gestures. This contradicts interaction-friendly design, and the Details tree already offers gesture controls for the same edits | `CONTRACT/✏️editing/📨️action-bridge/🦀️.rs:111-125`; default at `CONTRACT/../🧰️framework/🔨️modules/🛂️manifest/🕹️actions/📇️action-definition/🦀️.rs:43` |
| V1 | Medium | Action 17 | `set-worksheet-pin` is a window action (and a retained tool) for a setting of one window; it should be a window option only. The option already exists as WindowConfig plus measure, so the action is redundant in the user model | `…/📌️worksheet-pin/🎛️control.rs:27-34`, `XLSX/✏️editor/🦀️.rs:348`, `XLSX/✏️editor/🦀️.rs:363` |
| V2 | Medium | Interaction 24 | Navigator pick is app-wide (every unpinned grid follows it) but declared as an interaction with `broadcast: false`, outside the Tool taxonomy | `…/📌️worksheet-pin/🪟️windows.rs:182-199`; unpinned grids follow it at `…/📌️worksheet-pin/🦀️.rs:40-51` |
| V3 | Medium | Interaction 25 | Cell pick is `broadcast: true` for a window's own grid content, so it is neither window-specific nor a declared app Tool | `…/📋️clipboard/🦀️.rs:48` |
| V4 | Medium | Interaction 26 | `artifact-tree` is an app-wide navigation selection with `broadcast: true` and no Tool declaration | `CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs:38` |
| V5 | Low | Panel 27 | Activity is an app-wide status panel with no slot in the taxonomy | `…/📶️activity/🦀️.rs:10-18`, `editor/🦀️.rs:693` |
| V6 | Low | Panel 28 | Artifact tree tab is an app-wide Tool host with no slot in the taxonomy | `CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs:15-24` |
| V8 | Medium | Window 23 | Source is one purpose, but its typed raw-XML Apply is a typed route where Details gestures exist for most edits (gap G2) | `CONTRACT/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs:362-368` |
| V9 | Low | Window 22 | Adding text, attribute or element inserts a placeholder (`name` = "name", element "element") that the user must then retype, so a typed step follows a gesture (gap G3) | `CONTRACT/✏️editing/🪟️details/🧱️xml-tree/🦀️.rs:124-128`, labels `…/🏷️labels-and-controls/🦀️.rs:97-100` |
| V10 | Low | Command 6 | The palette path of `create-array-formula` requires a typed `range` (hidden from palette, so only agents and tools reach it) | `…/🪟️main/🦀️.rs:38, 42-46` |
| V11 | Low | Window 20 | Grid body mixes the table, a formula input line and a pin select. The input line is a second purpose inside one window | `…/🪟️main/🦀️.rs:142-183`, `…/📌️worksheet-pin/🎛️control.rs:36-60` |
| V12 | Low | Window 21 | Navigator body mixes choosing a sheet with lifecycle editing (rename, move, remove, add) | `…/📌️worksheet-pin/🪟️windows.rs:106-179` |

Also noted, not counted: the strict and transitional editors repeat the base tool and window lists (`strict/✏️editor/🦀️.rs:150, 324, 345-347`; `transitional/✏️editor/🦀️.rs:148, 322, 343-345`). This is duplication, not a model violation.

## 3. Interactive gaps (typed text where a gesture would do)

| ID | Where | Gap | Fix direction |
| --- | --- | --- | --- |
| G1 | Commands 11 to 16 in palette | Typed XML paths and full-source text in the palette (V7) | Hide from palette (`with_in_palette(false)`) and keep the Details gestures as the only path |
| G2 | Source window Apply | Free typed XML where Details controls cover most edits (V8) | Keep Source as a read-only view, or limit to a clearly separate advanced path |
| G3 | Details add controls | Add then retype a placeholder name (V9) | Prompt for the name inline at add, or use a named template per element |
| G4 | Palette path of `create-array-formula` | Typed range when a selection exists (V10) | Keep hidden; grid path already uses selection |

Not gaps (inherent typed input): cell values, worksheet names on rename, XML key rename, formula text in the array line. Not gaps (already gestures): pin select, sheet move up and down, sheet remove, sheet add with a generated name, array range from the cell selection.

## 4. Summary

- Items checked: 29.
- Violations: 12 (V7 High; V1, V2, V3, V4, V8 Medium; V5, V6, V9, V10, V11, V12 Low).
- Worst: V7, raw-XML path and whole-document commands are palette-visible with typed input, contrary to the interaction-friendly rule and to the Details gesture model.
