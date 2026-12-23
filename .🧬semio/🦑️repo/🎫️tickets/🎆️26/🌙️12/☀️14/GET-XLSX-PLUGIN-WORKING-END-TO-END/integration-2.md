# Integration 2: trunk plus all finished feature stages, 2026-12-22

Stage `Z/integration-2` (`tree/`, `base/`, `stage.json`), 279 files, 149 of them new. Not landed. `Z/integration` and the feature stages were
not edited. **No Rust was compiled, no TypeScript typechecked, no DOM test or browser run.** `B` = XLSX base subset.

## Merge

Order: clock, data-safety, structure, grid, grid-2, grid-3, find, csv, sort-filter. Three-way with each file's own ancestor
(`git merge-file` on copies). Textual conflicts: `recalculation` (clock vs data-safety, then sort-filter) and the grid main window (imports).
`Z/styles` is not included. Newer live changes to the two i18n files were merged in at the end.

## Overlaps and how they were decided

| Overlap | Decision |
|---|---|
| Recalculation | The clock's entry points stay; sort-filter's table-header follow-ups run first, its hidden rows and `rows_changed` feed the clock's `recalculated_from`. |
| Window transient (find, sort-filter) | One owner `✏️editor/🪟️grid-window` (`XlsxGridWindow { find, data }`); one panel is open at a time. |
| Composition | `xlsx_grid_window` builds the panels, debits their subtree cost, then renders the grid with find's marks. |
| Native factories (third `native:` block) | `snapshot_details_editor_support!` accepts any number of blocks. |
| Protection | Range Delete, replace, import, row/column edits, array, sheet, format, filter and table gestures use `cell_rules`. Sort keeps its stricter check. |
| Recalculation callers | Clear, replace, import, array, structure, sheet, view and data gestures take the host clock. Paste, cut and details-pane edits have none. |
| Hidden rows | One source of truth: `<row hidden>` plus the AutoFilter's criteria (`data_region::row_visibility`). Hidden inside a filtered range with criteria counts as filtered, otherwise manual; SUBTOTAL 1-11/101-111 rely on that. |
| Filtered ranges | Copy, clear, fit and row-size changes act on visible rows; paste shifts formulas per source row; cut is refused. |
| Data windows vs hidden rows | Window `rows` now counts **shown** lines; hidden rows get no record; the renderer maps rows by their record number. |
| One undo | One gesture is one `Emit`. Exception: cut then paste (move) is still two. |

## Command opcodes (`XlsxEditorCommand`)

| 0 SetCell | 1 SetArrayFormula | 2 CreateArrayFormula | 3 AddWorksheet | 4 RenameWorksheet |
|---|---|---|---|---|
| 5 MoveWorksheet | 6 RemoveWorksheet | 7 SetWorksheetPin | 8 Recalculate | 9 ClearCells |
| 10 SetGridView | 11 Find | 12 Delimited | 13 EditLines | 14 Data |
| 15 FormatCells | 16 Fill | 17 Annotate | | |

Mutation binary tags after `SetArrayAnchor`: 27 insert_lines, 28 delete_lines, 29 set_sheet_layout, 30 set_reference_places,
31 reorder_rows, 32 set_row_filter, 33 create_table, 34 remove_table, 35 resize_table, 36 rename_table_column, 37 restore_data_region,
38 set_cell_formats (integration-3), 39 set_annotation, 50 rename_table, 51 convert_table_references, 52 set_calculated_column (integration-4).

## Registrations applied

Command enum, decoder bound, work items and roster; mutation enum, conflict paths, kinds, text codec, grammar, JSON union, TypeScript,
proto, GraphQL, kind law, oracle manifests; Base, Strict and Transitional editor roots; manifest commands and dialogs; fault notices;
`Cargo.toml` and the XLSX lock (csv-snapshot and its closure).

## Changed-rows order law (review doubt 4)

Neither path refused duplicates before. Now an edit may not **add** an order violation to a worksheet (`worksheet_order_violations`):
the general apply counts before and after; the row-local path accepts only rows with a valid `r` strictly between their neighbours and
unique ascending cells, and otherwise defers to the general path. A new sheet may not hold one cell twice. Files that already carry
disorder stay readable and editable. Law: `B/🧪️tests/🔬️performance/incremental.rs` with fixture `🧮️row-order` (13 cases, Python oracle).

## Defects found and fixed

1. Line edits (structure) went through the bounded reducer, which has no selection: they would always have failed. Now a retained job.
2. CSV import into a new sheet skipped identity finalization.
3. Structure, import, find start and data pointer ignored range picks.
4. Grid main window used a removed variable after the merge (superseded by grid-3).
5. Viewer window did not match grid-2's kit signature (grid-3 had fixed it).
6. Data windows counted logical rows: a filter hiding more than 90 consecutive rows left the screen blank below. Ctrl+arrows, Home/End
   and Enter in a range could land on hidden lines.
7. Sort-filter's header filter buttons had no renderer: added (view key `filters`, table `Submit` binding, `Alt+Down`, four en/de names).
8. Action views stripped the content-paging marker from table bodies (grid-3 doubt 1 held): `"table"` added, fixture and oracle updated.
9. Missing TS/proto/GraphQL mirrors of sort-filter's mutations; a duplicate TS import of mine.
10. A wrong `include_str!` path in the selection-summary test.

Grid-3 doubt 2 does **not** hold: native wgpu strips the marker and adds it only for scene kinds (offset 0); nothing in the wgpu web path
adds it. Grid Delete: the `change` intent's input does reach the command arguments (read in renderer and guest).

## Checks run

rustfmt parses all 164 staged `.rs`; Bun transpiles all 34 `.ts`/`.tsx`; 496 include/`#[path]`/`mod` targets resolve; JSON and the lock
parse; 15 Python oracles pass; 68 grid rule and geometry tests (incl. 2 new) pass on an overlay copy with a stub react port; the
paging rule passes its fixture on a copy with stubbed package imports.

## Open doubts, ranked

1. Everything Rust is uncompiled; most hand-merged: editor roots (three), `commands`, `grid-window`, find/data jobs, `lines.rs` work.
2. No DOM test ran; the grid view changed for hidden rows and filter buttons. `filter-open` relies on the selection intent being handled
   before it. Typecheck of the i18n keys and `GridView.filters` pending.
3. Data-window row records against the item budget, and about 4,000 DOM cells per selection change (grid-3).
4. Hidden lines far from the window are averaged in the view description on sheets with very many differently sized runs; window requests
   there are approximate until the exact runs arrive. Hidden columns still use one of the 64 window columns.
5. Protection: raw XML edits in the details pane bypass it; line deletion only blocks on stored locked cells.
6. Paste, cut and details-pane edits recalculate without a clock; structural mutations get volatile values from appended follow-ups.
7. Table header renames exist in two places (paste path and typed-entry follow-ups); by reading they do not both fire.
8. Other workspace locks and the Hub Office component descriptor are not regenerated.

## Still to build

- wgpu has no cell grid, so none of the grid features (slice-grid-3.md lists the steps).
- Table look (header and banded rows from `tableStyleInfo`) is `Z/styles`' job; the viewer draws no hidden rows or filter buttons.
- A live announcement for filter results ("3 of 120 rows shown").

## Targets for the first build

`cargo test` for `semio-plugin-window-kits`, `-window-kits-rich`, `-window-transient`, `semio-s-artifact-stdio-xlsx-base` (all targets)
with its model, mutations, commands and calculation crates, Strict and Transitional; React renderer tests and typecheck.
Land with `--rebase`; live files move.
