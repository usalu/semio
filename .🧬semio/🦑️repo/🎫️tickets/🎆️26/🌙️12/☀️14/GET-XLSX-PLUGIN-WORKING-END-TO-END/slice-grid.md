# Slice 1: spreadsheet keyboard and selection (grid lane), 2026-12-22

Stage `Z/grid` (`tree/`, `registration.md`). Not landed. No Rust compiled, no vitest, no browser.

`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `I` = `R/🗣️Interpreter`, `B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`.

## The open question: clipboard keys while a cell input has focus

Confirmed from source (not run): `handleAppKeydown` returns when `controlOwnsKeyboardEvent` is true, which it is for every input, so app copy/cut/paste never fired after a click. Now a selected (not edited) cell carries `data-cell-mode="select"`: modified chords on its input go to the app, so they act on cells. In `enter`/`edit` mode they stay with the text, including Ctrl/Cmd+Z and Y on a still unchanged draft.

## Built

- Every table bound to a selection domain is a cell grid (`I/🧮️cell-grid`). Today only the XLSX editor binds one. Tables without a domain are unchanged; the old pick code was removed from `TableView`.
- Modes select / enter (typing) / edit (F2, double click, Ctrl+U on macOS). The selected cell keeps its input focused with the text selected, so typing replaces and input methods compose. A selected cell shows the formatted value, F2 shows the source.
- Enter, Shift+Enter, Tab, Shift+Tab commit and move, cycle inside a range, and Enter returns to the column a Tab run started in. Escape drops the draft.
- Arrows, Home, End, Page Up/Down, Alt+Page, Ctrl/Cmd+arrow (data edge), Ctrl/Cmd+Home/End, all with Shift. Shift+Space row, Ctrl+Space column, Ctrl/Cmd+A or Ctrl+Shift+Space all. Shift+Backspace collapses, Ctrl/Cmd+Backspace scrolls to the active cell.
- Click, Shift+click, drag, Ctrl/Cmd+click; row numbers and column letters select whole rows and columns (click, drag, Shift); corner button selects all.
- Touch: tap selects, tap on the selected cell edits (no keyboard before that), two drag handles extend.
- Delete (also Backspace on macOS) empties the whole selection with one `clear-cells` command, so one undo step. Windows Backspace starts an empty edit.
- Copy/cut/paste accept ranges reaching beyond the materialised window (still at most 16,384 cells). Clear has no size limit: work follows occupied cells.
- ARIA grid with row and column headers, `aria-selected`, roving tab stop, live region with the active address or `B2:D5 selected, 4 × 3 cells`. en and de labels.
- Tab leaves the grid after Escape, or at the first/last column.

## Contract changes (domain neutral)

- **No change to `TableProps`/`TableRowProps` or any wire schema.**
- A pickable table may carry a second binding, trigger `change`: its action empties the picks, sent as input `{merge, method, targets}`; its args `{dataRows, dataColumns}` give the used part of the grid.
- Range pick id `range:<top>:<left>:<bottom>:<right>:<table key>:<cell id>` (zero-based logical positions). Guest twin `TableRangePick`; a single materialised cell keeps its own id. A domain that reads picks must accept both.
- Window kit: `TablePicks` gained `edit: Option<TableCellEdit { clear_action, data_rows, data_columns }>`.
- `controlOwnsKeyboardEvent` / history yield know `data-cell-mode`. `InputView` reads `GridCellContext`; outside a grid it behaves as before.
- Slice 2 needs no contract change for row numbers (done), name box/go-to (renderer state), formula bar (active cell's value is in the renderer; long values are in a text surface) and sum/average/count (guest reads the picks, like the array engagement).

## Files shared with stage-full

Started from the `stage-full` copy, to merge:
- `B/✏️editor/📋️clipboard/🦀️.rs`
- `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`

All other staged files come from the live tree. `registration.md` edits `B/✏️editor/🦀️.rs`, the command enum and the Strict/Transitional editors (`stage-full` holds the editor roots).

## Verified

- `repo tools exec --light bun -- test I/🧮️cell-grid/rules.test.ts`: 56 pass (keys, Enter/Tab, data edges incl. streamed, range ids), run in the stage.
- openpyxl: 3 range ids match A1 rectangles; 5 clearing cases match (`oracle.py` beside each fixture).
- Staged TS/TSX transpile with `bun build --no-bundle`; new Rust files and the clipboard parse with `rustfmt`.

## Unverified

- All Rust (kit, clipboard, `clear`, window, laws) is uncompiled; no TypeScript typecheck.
- DOM laws (`I/🧪️tests/🧮️cell-grid`, changed `📊️table-picks`) never ran. Nothing was tried in a browser, with a screen reader, a real IME or a touch device.
- Assumed: a `change` intent's input map is merged into the command args as the pick intent's is; extra args (`dataRows`, `merge`, `method`) are ignored by command admission.
- Edge oracle: no third-party library computes Ctrl+arrow; that fixture is checked only against our code.

## Limits

- The wgpu target is unchanged: it has the old pick behaviour and still reads the `📊️table-picks` scenarios, which the React grid no longer follows. Twin work is open.
- Ctrl/Cmd+arrow over unmaterialised cells streams window by window (status text, Escape cancels). Very long filled columns are slow; a guest-side edge index would fix it.
- Ctrl+click toggles single cells; it cannot punch a hole into a range or add a second range.
- A range pick is by position: a peer inserting sheets or rows does not move it.
- Not in this slice: Ctrl+Enter fill, Alt+Enter line break, point mode.
