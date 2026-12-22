# Slice 2 and the view part of slice 6 (grid lane), 2026-12-22

Stage `Z/grid-2` (`tree/`, `registration.md`). Not landed. No Rust compiled, no typecheck, no DOM test, no browser.

`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `I` = `R/🗣️Interpreter`, `B` = the XLSX base subset.

## Order of merging

`Z/grid` first, then `Z/grid-2` on top. Files present in both: the `Z/grid-2` copy supersedes (it contains the grid changes). `Z/styles/grid-contract.md` does not exist, so no cell-style contract is included.

**Bug in `Z/grid`, fixed here:** `🧮️cell-grid/🖼️view` and `🧷️context` import `../../../../⚛️react-port`, which does not exist; it is `../../../⚛️react-port`.

## Built

Name box and formula bar (`I/🧮️cell-grid`)
- Name box shows the address, range or defined name; accepts `B3`, `B3:D5`, `B:D`, `3:5`, `Sheet2!A1`, a defined name; Ctrl/Cmd+G focuses it. Other sheets are switched with the ordinary pick intents.
- The formula bar renders the active cell's own input node a second time, so draft, completion and signature help are the cell's. Enter/Tab commit and move, Escape drops the draft. Long values are edited in the bar (the cell shows a preview).
- Count, numbers, sum, average, min, max of a selection: `table.selection-summary.v1` on the read-only query lane, in slices of 20,000 cells, cancelled by a new selection. No workbook scan (binary search to the first row).

Sheet view
- Widths and heights: drag, double-click auto-fit, keyboard on the header separators, exact value in file units, several at once. Hide/unhide (toolbar, Ctrl+9/0, with Shift to unhide).
- Freeze rows/columns/both, zoom, merge and unmerge. Merging that would delete values warns first; the mutation also refuses unless `discard` was chosen.
- New mutation `set-sheet-layout` (`<cols>`, `<row ht hidden customHeight>`, `<pane>`, `zoomScale`, `<mergeCells>`), inverse restores the original nodes. One command = one undo step.
- en/de labels; frozen cells stay in logical DOM order with logical `aria-rowindex`/`aria-colindex`.

## Contract changes (domain neutral, no wire schema change)

- A grid table may carry a `delta` binding: its action persists view changes (input `{change, sheet, revision, ranges, value}`, binding args stripped), its args describe the view `{scope, revision, zoom, frozenRows, frozenColumns, rows, columns, merges, marks, units, sheets, names, summary}` (`🧾️description`; guest `TableGridView`). Without it a table behaves as after `Z/grid`, except that the status lines are now siblings of the `role=grid` element.
- With frozen lines, `rows` children and `columns` start with the frozen ones; windows and requests count only the rest.
- The grid computes its own window requests from the line sizes (`useTreeWindowPublisher`).
- A range pick published by an app (not made by the grid) moves the grid there and scrolls, loaded or not; a re-mounted grid adopts it.
- `args.marks` (flat row, column pairs) highlights cells.
- A container with an `abort` binding is a dismissible region: Escape fires it, `args.focus` (child key) and `args.serial` focus a control, focus returns on close.
- Announcements: the existing `.live(Liveness::Polite)`; no change.
- App chords on a selected cell: as in `Z/grid`.
- Window kit: `TableGridView`, `TableLines`, `TableRangePick::id`; `editable_table_window_row_picking` takes `column_at` instead of an offset; the prepared matrix render takes `TableLines`, passes `&[usize]` columns and has a new `view` argument.
- `GridCellState` gained `surface` and `focus`.

## What Z/find must change (I did not edit it)

1. Jump (`find/job.rs`, `publication`): publish a range pick instead of `clipboard::cell_id`; `ordinal` is the sheet's position in `project_worksheet_index`:
   ```rust
   let scope = clipboard::cell_id(&sheet, 1, 0);
   InteractionWrite::replace(CELLS_DOMAIN, CELL_GRANULARITY, [TableRangePick { top: row - 1, left: column, bottom: row - 1, right: column, scope: &scope }.id(&format!("xlsx-sheet-{ordinal}-grid"))])
   ```
2. Search start (`run`): accept range picks too: `TableRangePick::parse(id).and_then(|pick| clipboard::parse_id(pick.scope).map(|(sheet, _, _)| (sheet, pick.top + 1, pick.left)))`, else `clipboard::parse_id(id)`.
3. Highlight: render with `main::render_marked(<same arguments as render_indexed>, &marks)`, `marks` = zero-based `(row - 1, column)` of the hits on the displayed sheet (first 128).
4. `view.rs` `decorate`: always return the `xlsx-find-layout` column, also without a session, and put the bar lines into their own child stack, so the grid node keeps its identity.
5. On that bar stack: `.try_on_with(ui::Trigger::Abort, bar.action(job::CLOSE)?, …)` with `{windowId, name: sheet, focus: "xlsx-find-query", serial}`; `serial` should count opens (not `generation`) so a repeated `mod+f` refocuses.
6. Status lines: add `.live(ui::Liveness::Polite)`.
7. `job::OPEN_REPLACE => command.with_keys("ctrl+h")` (macOS keeps Cmd+H; Ctrl+H works on all platforms).
8. Opcode: `clear-cells` takes 8; renumber `Find`.

A window pinned to another sheet still does not follow a result.

## Files shared with other stages

- With `Z/integration` (merged by me, please review): `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` (integration copy + grid + grid-2), `B/✏️editor/⚡️sheet-index/🦀️.rs` (adds `layout`).
- With `Z/grid`: renderer grid files, table kit, input views, i18n, `I/🟦️.tsx`.
- With `Z/structure` (shared data, not files): worksheet `<cols>`, `<row ht customHeight hidden>` and empty rows, `<mergeCells>`, `<sheetViews>` (`zoomScale`, `pane`, `selection`); defined names are only read. Both add mutation variants, command variants and binary tags (mine: 29).

## Verified

- `bun test`: 62 pass (56 grid rules, 6 geometry/summary), run in a scratch overlay with a stub react port.
- openpyxl 3.1.5: 13 view steps, 3 summaries, column names, references, merge growth.
- Staged TS/TSX transpile; relative imports resolve. Rust files parse with `rustfmt`.

## Unverified

- All Rust (mutation, planner, summary, kit, window, laws) is uncompiled; no TypeScript typecheck.
- DOM laws `I/🧪️tests/🗺️grid-view` and `🧮️cell-grid` never ran. No browser, screen reader, touch or IME.
- The viewport row cap learned from short windows, sticky frozen panes under CSS `zoom`, and drag resizing need a browser.

## Limits

- **The 128-node UI document budget** allows about `128 / (columns + 2)` rows (about 11 rows at 9 columns); frozen rows take at most half, frozen columns at most 8. Narrow file widths mean more columns and fewer rows.
- Columns the file leaves unsized are 128 px (an application default), rows 20 px.
- A merged area whose anchor is scrolled out of the window shows blank; only the first 64 merges in view and 64 sheet and 64 defined names are sent.
- Column auto-fit counts characters (not glyph widths, not number-format output), at most 64 columns. A row edit creates at most 10,000 rows. Summaries include hidden cells.
- The worksheet revision covers the cell data only, so concurrent view changes are last-writer-wins.
- Ctrl+9 and Ctrl+0 are reserved by some browsers; the toolbar covers them. `mod+f` is not delivered while a text field has focus.
- wgpu cannot follow: it has no cell grid (see slice 1), so also no name box, formula bar, summary, sizes, hidden lines, freeze, zoom, merges, marks or dismissible region.

## Targets

- `cargo test -p semio-plugin-window-kits-rich` and `-p semio-plugin-window-kits` (table kit)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-mutations`
- `cargo test -p semio-s-artifact-stdio-xlsx-base` (with `--test editor_laws --test mutation_laws`)
- TypeScript: `@semio-tech/framework-renderer-react:test` (renderer, includes `I/🟦️.tsx` suites) and the typecheck of that project and of `@semio-tech/ui-react` (i18n keys)
- Python: `B/✏️editor/🗺️sheet-view/🧪️tests/🧫️fixtures/oracle.py`, `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧮️grid-view/oracle.py`
