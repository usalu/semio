# Slice 21: pictures and charts, 2026-12-22

Stage `Z/drawings` (`tree/`, `base/`, `registration.md`, `files.txt`). Grid lane. **No Rust compiled or run, no `tsc`, no DOM test, no
browser, Excel not tried.** `B` = XLSX base subset.

## Reused

- Picture transport: the window-resource page protocol (`WindowResourceRequests`, `WindowResourceReader`, `setFormPage`).
- Grid data window (packed carriers), file picker effect `RequestFileOpen`, number masks, theme colours, rule-panel controls.
- No web chart renderer exists (`LineChart`/`ChartScale` are terminal only; the print product draws LaTeX), so the geometry is new. No new dependency.

## Built

| Part | Behaviour |
| --- | --- |
| Pictures | PNG, JPEG, GIF, SVG (raster fallback) at two-cell, one-cell and absolute anchors; editor and viewer; scroll, zoom and frozen panes; one picture requested at a time; bytes sent only on request |
| Charts | column, bar, line, area, pie, doughnut, scatter; clustered, stacked, 100 %; current cell values, series colours or theme accents, title, legend, axis titles, bounds, number formats; hidden data table with each chart |
| Other types | title and an en/de note; part untouched |
| Editing | insert picture (file), chart from selection, move and resize (pointer, arrows, Shift+arrows, Ctrl for 1 px), delete, name and alternative text, chart type, grouping, title, legend, data range; one mutation per change, inverse is the package diff |
| Panel | "Charts and Pictures…": object list and fields as ordinary controls; Enter or double click on an object opens it |
| Shapes, text boxes | shown read-only with plain text and solid fill/outline; movable and deletable |
| Bounds | picture: 3 MB and 40 MP on insert, 4 MiB data address on display (else a note); series over 1,000 points show the extremes of 500 stretches; 32 series; 400,000 cells per reference; only objects reaching the materialised lines are read; list at most 160 KiB |

Code: `B/🧬️schema/🧬️mutations/{🖼️drawings,🖼️set-sheet-drawing}`, `B/✏️editor/🖼️drawings`, `window-kits/📊️table/🖼️figures`,
`🗣️Interpreter/🧮️cell-grid/{🖼️figures,📈️chart,🗽️figure-layer}`.

## Contract changes (domain neutral)

- `TableDataSource` gains `has_drawings()` and `figures(frozen, rows, columns) -> Option<TableDrawings>` (defaults: none).
- New data-grid children `grid-figures` (list) and at most one page carrier keyed by its window-resource page key.
- `Trigger::Commit` on a table carries figure gestures as `{sheet, value: JSON {id, change, revision, anchor}}`.
- `TreeWindows::resource_requests()`; 24 records are kept free of rows on a sheet with drawings.
- Labels `ui.host.tableFigure{Picture,Chart,Object,Help,Reduced,Category}` (en, de).
- Mutation `set-sheet-drawing`; editor command `Drawing` (lines in `registration.md`).

## Shared with other stages

- From `Z/rules` (mine are its copies plus changes): table kit, data grid, grid view, both i18n files, `🪟️grid-window`, find/data/annotate/rules `job.rs`.
  `Z/rules` copies lack `styles-2`, so merge three-way against `base/`.
- From `Z/integration-3`: editor and viewer main windows, tree kit (`data-window/🟦️.ts` is in the stage but identical to its `base/` copy, so there is nothing to merge).

## Checked

- `figures.test.ts`: 14 pass (10 chart types/groupings and 3 anchors against an independent Python geometry model, keys, frozen panes).
- Drawing oracle: openpyxl writes the fixture workbook (5 charts, 1 picture), reads it back, and parts, content types and targets agree.
- `rustfmt` parses the 20 staged Rust files; Bun transpiles the staged TS/TSX.

## Unverified

- All Rust, types and borrows checked by reading only. Most doubtful: `drawings::plan` (package diff, owner and part indices), `job.rs`
  (derived from the rules job), `RAW_BYTES` of 4 MiB in the tool contract and command codec bounds.
- `drawing laws` (`B/✏️editor/🖼️drawings/🧪️tests`) not run; openpyxl and Excel have not opened a file written by this editor. Element
  order follows the schema from knowledge.
- The layer, picture paging, gestures, focus and screen reader in a browser. The figure elements sit inside the grid's row group, which
  is not valid ARIA grid content.
- Whether the UI contract accepts a `commit` binding on a table and whether the dialogless `RequestFileOpen` from a retained job reaches the host.

## Limits

- Not drawn: combo, radar, bubble, stock, surface and 3-D charts (note), EMF/WMF/TIFF pictures, group shapes and SmartArt (note).
- Simplified: no data labels, trend lines, secondary axis, log or reversed axes, date axis spacing, rotation, crop, theme colours of shapes, chart area formatting.
- Changing type, grouping or data rewrites the plot area: series fills are kept when the type stays, other per-series settings are lost.
- "Apply" that changes both the name or alternative text and the chart writes two mutations in one undo step.
- Objects cannot be moved onto another sheet; no copy/paste of objects; wgpu has no cell grid.

## Targets

- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`--lib drawings::tests`, `editor_laws`, `mutation_laws`)
- `cargo check -p` of `-xlsx-base-mutations`, `-commands`, `-strict`, `-transitional`
- `cargo test -p semio-plugin-window-kits -p semio-plugin-window-kits-rich` (`data_grid_laws`)
- `bun test …/🧮️cell-grid/🖼️figures/figures.test.ts`; `@semio-tech/framework-renderer-react:test` and typecheck of it and `@semio-tech/ui-react`
- `.venv/bin/python -I …/✏️editor/🖼️drawings/🧪️tests/🐍️oracle.py` (with a written `.xlsx` as argument to check it); `…/🗽️figures/oracle.py`
