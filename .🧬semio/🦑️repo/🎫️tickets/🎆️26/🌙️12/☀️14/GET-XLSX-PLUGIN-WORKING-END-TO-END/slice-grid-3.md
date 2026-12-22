# Grid lane 3: a full screen of cells, 2026-12-22

Stage `Z/grid-3` (`tree/`, `grid-contract.md`, `registration.md`). Not landed. No Rust compiled, no TypeScript typecheck, no DOM test, no browser.

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `I` = `P/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter`, `K` = `P/🔌️plugin/🪟️window-kits`, `B` = the XLSX base subset.

## The limit was real, and worse than slice-grid-2 says

Read from source, not measured.

| Limit | Value | Scope | Where |
|---|---|---|---|
| Node records | 128; rows may spend 128 − 1 − 24 = 103 | per surface document (one window body), not per table or per publication | `🖱️ui/🧬️contract/📏️budget/🧬️schema`, `TreeWindows` |
| Matrix rows | `remaining / (columns + 2)` | per table | `render_indexed_matrix_picking_prepared_with_id` |
| Columns per table | 16 (`TABLE_COLUMN_WINDOW_MAX`), lists hold 32 | per table | table kit |
| Reconcile items / bytes | 4,097 / 8 MiB | per surface | `🧠️runtime` limits |
| Text | 512 bytes per string | per field | `UiText` |

With one row record plus one input per cell that is about 9 rows at 9 columns and 5 rows at 16; **30 columns could never be shown at once**. Frozen rows took half of it. Scrolling: the renderer shrank the viewport to the rows the guest could serve (`tableWindowViewportCapRowsV1`), so the table was a short strip and the rest of the window stayed empty; a scroll step re-requested the window and showed blank spacers until it came.

Why the caps exist: the document is retained, reconciled, copied and retired in fixed-size arenas on host and guest, so one plugin cannot grow host memory or stall a turn. The retained intake yields every 4,096 steps; that spreads work over frames and does not limit the window. I did not find a fuel limit that bounds the window.

## Design

No cap is raised and no wire schema changes. A grid table has:

- one packed text leaf per materialised row (`d<row>` = `[row, firstWindowColumn, "text" | ["text", styleId], …]`), one record each, the same packing as scene lanes;
- one carrier `grid-head`: column names, pick id prefix, edited cell, style table;
- one `TableRow` with the input of the **active cell only**. The renderer files the active cell as two zero-row window requests (`<table>.active-row`, `.active-column`), so drafts, revisions, completion, array formulas and long-value editing are the existing controls.

Rows are keyed by row number, so the existing reconciler does the delta: a scroll step publishes the rows that entered, an edit the rows whose text or style changed. The granularity is the row, not the cell.

The guest serves a data window only to a host that already advertises content paging for the body (`WindowResourceRequests::receives_content`). React does; the native wgpu shell does not and keeps the old per-cell path.

Explicit bounds: 90 rows, 64 columns (16 frozen), 160 serialized bytes of display text per cell (clipped with `…`, full value in the editor), 256 styles, 8 records reserved for head and editor. One full window is 90 rows + head + editor ≈ 95 records.

Ahead of time: 14 rows and 6 columns beyond each edge; a new window is asked for when the viewport comes within half of that. A cell that has not arrived is blank, never another cell's data (each row record names its first column).

Typing before the control arrives goes into a placeholder input in the cell; the text is handed to the real control when it comes, and Enter or Tab is applied after that.

## Built

- Kit: `TableWindowKit::render_data_grid`, `TableDataSource`, `TableDataGrid`, `TableCellStyle` (`K/📊️table/🧮️data-grid`); `bind_picks`/`bind_view` factored out of the old renderer. `TreeWindows::{receives_data_windows, take_position, try_debit_subtree}`; `packed_text_leaf`.
- Renderer: `I/🧮️cell-grid/🗜️data-window` (decode, request windows, styles); the grid view draws data rows, styles, the placeholder, frozen panes, merges, marks and selection; node tree picks the grid for any data table.
- XLSX editor and viewer windows both serve data windows. The viewer becomes a selectable read-only grid without picks sent to the guest.
- **Fixed on the way:** `Z/grid-2` changed the kit's prepared-matrix signature but not `B/👁️viewer/…/🪟️main/🦀️.rs`, which would not compile after it. The copy here is updated (from the `Z/integration` = `stage-full` copy).
- No new user-visible strings.

Styles: XLSX only aligns by value kind. Workbook fonts, fills, colours and borders are **not** mapped; `Z/grid-3/grid-contract.md` tells the styles lane what to fill.

## Contract changes (domain neutral)

- A table with a `grid-head` child is a data grid: `columns` empty, rows are text leaves. The renderer draws it as a cell grid even without an interaction domain.
- Two new window request keys per data grid: `<table>.active-row`, `<table>.active-column` (`offset` = position, `rows` = 0).
- The content-paging marker now also means "this host draws data windows".

## Laws

- Rust `K/📊️table/🧪️tests/🔬️data-grid`: 88 × 42 window = 91 records, 3,696 cell reads, under the item cap, under 16 bytes per short cell; a scroll step changes exactly `d88`; an edit changes exactly `d10`; clip and style records match the fixture. **Not run.**
- DOM `I/🧪️tests/🗜️data-grid` (registered in `I/🟦️.tsx`): 1,800 cells, one input, logical counts, style, pick id, typing before the control. **Not run.**
- `bun test` `data-window.test.ts`: 4 pass, run on a scratch copy.
- `oracle.py` (json, openpyxl) beside the fixture: passes.
- Staged TS/TSX parse; `rustfmt` parses the Rust test.

## Files shared with other stages

- With `Z/grid` and `Z/grid-2` (mine supersede): table kit `🦀️.rs`, grid view, node tree, `I/🟦️.tsx`.
- With `Z/grid-2`, `Z/integration`, `stage-full`: `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`.
- With `Z/integration`, `stage-full`: `B/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs`.
- From live, in no other stage: tree kit, window crate `🪟️window/🦀️.rs`.

## Unverified

- All Rust is uncompiled. In particular the row-record item cost against the 3,328-item row budget: a shortfall shows as a shorter window, and the first law would fail.
- That every re-render after a command uses the surface's mounted view state (with the marker). The action view advertises only scene kinds (`withMountedScenePagingV1`); if a command response is rendered from it, the grid would flip to the per-cell path, and `"table"` must be added there and to its fixture.
- Whether the wgpu web build shares the React paging marker. If so it gets data windows it cannot draw.
- Ordering assumption: a commit is processed before the window request that follows it, so the left cell never shows its old value.
- Smoothness: about 4,000 DOM cells; a selection change re-renders all of them (no row memo yet). A fast fling shows blank cells until the next window.
- IME composition in progress when the real control replaces the placeholder; keys typed after a queued Enter; typing into the placeholder of a long-value cell is lost when its draft surface arrives.
- XLSX browser journeys that expect an input in every cell need a click first.

## Limits

- A merged area whose anchor is outside the window still shows blank.
- Wider than 64 materialised columns or taller than 90 rows (very large screens or zoom below about 50 %) shows blank beyond the window.
- Rows with many long texts cost more items; the window then ends early and the viewport shrinks to what was served.
- The guest still computes per-cell revisions for every window cell although only the active one is used.

## wgpu

Needs, and not built (not contained: layout, painter, pointer router and accessibility all read `TableRow` records, and there is no cell grid to begin with, see slice 1):
1. decode `grid-head` and the row leaves into columns and cells in `mounted_layout::document_table` and `table_section`;
2. paint `TableCellStyle`;
3. the cell grid itself (selection, keyboard, editor request);
4. then advertise the paging marker for table bodies and drop the per-cell path from the XLSX windows.

## Targets

- `cargo test -p semio-plugin-window-kits-rich` (`data_grid_laws`, `range_pick_laws`) and `-p semio-plugin-window-kits`, `-p semio-plugin-window-transient`
- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`--lib`, `--test editor_laws`)
- TypeScript: `@semio-tech/framework-renderer-react:test` and its typecheck; `bun test I/🧮️cell-grid/🗜️data-window/data-window.test.ts`
- Python: `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🗜️data-window/oracle.py`
