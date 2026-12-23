# Grid fixes: typing while scrolling, function keys, render cost (2026-12-22)

Edited `Z/integration-6/tree` directly (`Z = /private/tmp/claude-501/s/738254330466/scratchpad`). Not landed. Copy from before: `Z/grid-fixes-h/before-tree`, changed paths: `Z/grid-fixes-h/changed.txt`.

`I` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter`, `CG` = `I/🧮️cell-grid`.

## Causes and fixes

| Defect | Cause | Fix |
|---|---|---|
| Typing lost on scroll | The data grid draws only the lines of the served window; the active cell's control lived inside its row, so it unmounted with it (focus, caret, IME gone; Enter did nothing). | `CG/🖼️view`: the rows and columns of the active cell, and of the cell the editor still holds, stay rendered outside the window, at their offset, under the same React keys, so the DOM node is never moved. Typing, F2 and Escape scroll the cell back into view. |
| Old seed over newer typing (found) | The text typed into the placeholder stayed as `seed`; a remounted control applied it again. | Seed is dropped once a real control has it. |
| Edit of another cell marked the draft as conflicting and refused the commit (found) | `publicationRevision` is document-wide and vacant cells bind the sheet revision; `useCommitDraft` flagged any revision change on a dirty draft. | `I/✍️input-views`: for grid cells only a changed published value conflicts. Same cell: alert shown, draft kept, not committed. |
| Shift+F2 opened nothing | `tableGridKeyV1` took F2 with any modifier, and a selected cell kept all keys without Ctrl/Cmd. | F2 only unmodified; a selected cell hands F1–F12 to the app (`⌨️keyboard-chords`). |
| F9 (recalculate) | Same second cause. | Same fix. |
| Selection re-rendered every cell | No cell memo. | `GridCell` memo keyed on what a cell shows; handlers go through a ref. `select-none` of inactive cells no longer depends on the mode, so typing the first character re-renders only the active cell. |

Other shortcuts without Ctrl/Cmd: XLSX declares only Shift+F2 and F9. Alt+Down, Shift+Space, Ctrl+Space, Shift+Backspace are handled by the grid itself and were not affected.

## Safari file dialog: not fixed

Insert Picture and CSV import run a guest action first; the guest answers with `Effect::RequestFileOpen`, and the shell clicks a transient file input then (`requestFileSelectionV1`). The contract cannot open it from the click:

- No binding or `ActionDefinition` can declare "this action picks a file", so the shell does not know at click time.
- The only client-side file control (input kind `file`) commits the file name, not its contents.

Missing: a declarative pick on the action (`accept`, `readAs`, `maxFileBytes`, argument to receive the contents) that the shell opens synchronously in the click or key handler before it dispatches, in the manifest schema, Rust, TypeScript and the wgpu shell. That is a framework contract change. Whether current Safari really refuses here was not tried; if it does, `input.click()` fires neither `change` nor `cancel` and the request's promise never settles.

## Tested

- Vitest on the stage (`repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config Z/grid-fixes-h/config.mjs`, jsdom): 57 pass. The same laws over the old sources: 8 fail.
- `bun test CG/rules.test.ts`: 59 pass (F2 with modifiers, F9).
- `oracle.py` of `🧫️cell-grid`: 3 range ids agree with openpyxl.
- Laws: `I/🧪️tests/🗜️data-grid`, `I/🧪️tests/🧮️cell-grid`; fixture rows `selectedCellKeys`, `scrollAway`, `keys` in `🖱️ui/🧪️tests/🧫️fixtures/🧮️cell-grid`.
- Render law: compares React's props object per cell before and after a selection change; only the old and new cell change.

## Unverified

- No browser: focus and composition under real wheel, bar and touch scrolling, a real IME, and that the dialog or cell shortcuts work end to end. jsdom has no layout; scroll positions are stubbed.
- No `tsc`, no Cargo. That the guest keeps publishing the editor of an off-window active cell is read from `🧮️data-grid` (`<table>.active-row/.active-column`).
- F9 passes the chord test, but `ShellHost` then calls `resolveGestureKeyV1` from `⌨️gesture-keys`, which is not in the tree, so the last hop is unread and untested.
- Render cost assumes the shell passes a stable `context` to the grid; a shell re-render with a new one still renders all cells.

## Limits

- Tables without data windows (wgpu path, older per-cell guests) are unchanged.
- A row the plugin reports as hidden (a remote filter on the edited row) still takes the focus away; the draft stays.
- A conflicting draft can only be discarded. After Enter or a click elsewhere it stays with its cell and shows there again.

## Landing

`⌨️keyboard-chords/🟦️.ts` in the live tree has moved on since the stage copy (utility shortcuts, chord codes): merge, do not overwrite. The change is `FUNCTION_KEY` and one condition on the `CELL_SELECTED_SELECTOR` line.
