# Slice: sparklines, shapes and text boxes, 2026-12-23

Stage `/private/tmp/claude-501/s/120007659144/scratchpad/feat-figures` (`tree/`, `base/`, `registration.md`, `files.txt`), based on
`integration-8/tree` over live. That stage changed during this work (03:42: multi-area selection in six of these files); the
changes are merged into `tree/` and `base/` is the newer source. **No Cargo, nothing compiled; no DOM test, no browser, Excel not tried.** `B` = XLSX base subset,
`MU` = `B/🧬️schema/🧬️mutations`, `ED` = `B/✏️editor`.

## Design

- Two leaf crates: `MU/🔷️shapes` (`-xlsx-base-shapes`: read, write, outlines, draw model, groups) and `MU/✨️sparklines`
  (`-xlsx-base-sparklines`: read, write, `worksheet_with`, split, scaling, leaf `set-sheet-sparklines`).
- Shapes reuse `set-sheet-drawing` with three changes (`insertShape`, `setShape`, `order`) and fields `shape`, `order`. Its
  insertion undo now also covers objects without a part of their own.
- `set-sheet-sparklines` (binary tag 42) carries every `x14:sparklineGroup` element of one sheet. Diff is a sparse XML diff of
  the worksheet part; the inverse is the inverse package diff, admitted only if redo reproduces the state.
- Unknown content stays: an edit writes only the fields that differ from what the element already says.
- Editor: no new command variant or factory. Seven action ids join the drawing job (`insert-shape`, `insert-text-box`,
  `drawing-order`, `sparkline-open`, `-insert`, `-apply`, `-clear`). The panel above the grid is the dialog.
- Context menu: new renderer hook `🧮️cell-grid/🖱️menu` asks for menu id `table-grid` (hit: figure or cell); all three editors
  answer in `context_menu`. Opens by right click, Shift+F10 or the menu key.
- Display: preset outlines are path data in the unit square built in Rust, so grid and PDF draw the same geometry. Sparklines
  travel in the figure carrier (`TableDrawings.sparks`); the grid draws an SVG per cell with an `aria-label`, the PDF draws
  lines, bars and markers. The viewer uses the same path.
- Strict and Transitional share the base code; the sparkline extension keeps its Microsoft namespaces in both.

## Structural edits

| Operation | Sparklines | Where |
|---|---|---|
| Insert, delete rows or columns | data and location shift; a fully deleted range or location removes the sparkline, then its empty group and extension | `📐️line-edit/worksheet.rs` |
| Rename sheet | data follows (existing walk over `f` elements) | `🧭️canonical-edit/reference-places.rs` |
| Delete sheet | a data reference that became `#REF!` removes the sparkline | same, `severed` |
| Duplicate sheet | the copy reads itself (existing `FORMULA_ELEMENTS` walk; read, no law) | `🗂️sheets/duplicate.rs` |
| Copy, fill | written cells take the source sparkline with shifted data, or lose their own | `✍️written` `follow_sparklines` |
| Cut | data re-pointed by the existing move walk, locations move with the cells | same |

Paste and fill need no change of their own: the shared `follow_rules` calls `follow_sparklines`. Shape anchors move through the
existing `parts::drawing`; the structural law checks them beside the sparklines. Excel's behaviour here (in particular that a
plain cell pasted over a sparkline removes it) is from knowledge, not tried. Sort leaves sparklines in place.

## Painting, panel size, context menu

- Sparklines paint beneath the cell text and above the fill (`-z-10` in an isolated cell), inside the cell padding (4 px beside,
  2 px above and below in grid and viewer; the layout's 2 pt in the PDF).
- Panel budget, counted from source: the sparkline panel is 33 node records (16 fields, 8 colours, 5 buttons, 4 containers), a
  selected shape's panel at most 37. The body has 103 records for panels and grid, a grid with figures keeps 32 back, so about
  38 rows remain beside the largest panel alone. No paging added. A law asserts at most 40 records and that the ledger admits
  the panel (records and reconcile items).
- The grid menu has one entry point, the `contextmenu` event (right click, Shift+F10, menu key, and the long press that
  `feat-panels` dispatches as that event). It is taken only when the app declares a menu on the table
  (`TableDataSource::context_menu`, editor only), only on a cell in select mode or a figure, and the shell's rows stay below the
  app's. Other grids, edited cells and the viewer keep their former menu and, for long press, their former fallback.

## Files

`files.txt` lists 32 new and 46 changed files; anchors and reasons in `registration.md`.

## Verified

- Python oracles (`-I`): sparkline scaling, splitting and carrying on copy, fill and cut (openpyxl's formula translator shifts the
  references), structural edits of sparklines and anchors, sparkline cell geometry, shape reading and outlines; openpyxl loads a
  workbook with a written-form sparkline group (and warns that it drops the extension) and parses the shape drawings.
- `bun test` on a scratch copy: `sparkline.test.ts`, `figures.test.ts`, `menu.test.ts`, 26 pass.
- TypeScript strict typecheck of the eight renderer files through an overlay compiler host: no diagnostics.
- `rustfmt --check` parses every staged Rust file.
- `compile-rules-check.py` on integration-8 plus this stage, with limits: 0 errors.
- `integration-8-tools/hunt.py` (paths, names, traits, macros, orphans) on the same overlay: macro and orphan findings 0; its path and
  name candidates touching this stage are macro-declared names and enum variant declarations. It found two real errors (helpers
  `chart.rs` still used had been removed; a missing dev-dependency), both fixed.

## Unverified

- All Rust types, trait bounds and borrows: checked by reading only.
- The Rust laws (shapes, sparklines incl. transfer, `ED/🖼️drawings/🧪️tests/objects.rs` and `structure.rs`) have not run.
  `objects.rs` relies on the drawings fixture having numbers in B2:C4.
- Excel has opened nothing. openpyxl has not read a file written by this editor (needs a build); run the oracles with the file.
- Browser: the panel budget with several panels open at once, context menu placement and long press, sparkline painting,
  screen reader output.
- Lock files of the workspaces that resolve the two new crates.

## Overlap with sibling stages

Changed files a sibling stage also holds (`feat-clipboard`: 6; `feat-panels`: 18; `feat-pivot`: 17); land by three-way merge against `base/`. The overlapping hooks are small
additions (tool lists, `context_menu`, `follow_rules`, grid view cell class and root handlers).

## Limits

- Presets drawn and offered: 14; others draw as rectangles and stay in the file. Adjust handles, gradients (first stop only),
  effects and theme colour modifiers (`lumMod`, `tint` on `schemeClr`) are ignored in display.
- One formatting per text box: size, weight, colour and alignment apply to all runs; editing the text keeps only the first run's
  formatting. PDF text does not rotate with its shape and does not wrap.
- Text is edited in the panel, not on the shape. Groups are displayed, movable and deletable, not edited; pictures and charts
  inside a group are dashed frames. Rotating does not swap the cell anchor as Excel does.
- Copying from another workbook or as plain text carries no sparklines; a paste refused by protection leaves them.
- Date axis of sparklines is kept, not applied; hidden data is read like visible data.
- wgpu has no cell grid.

## Compile and test

- `cargo test -p semio-s-artifact-stdio-xlsx-base-shapes -p semio-s-artifact-stdio-xlsx-base-sparklines`
- `cargo test -p semio-s-artifact-stdio-xlsx-base-drawing-panels` (`object_tests`, `tests`)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-mutations`, `-p semio-s-artifact-stdio-xlsx-base-print`
- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`editor_laws`, `mutation_laws`)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-line-edit -p semio-s-artifact-stdio-xlsx-base-clipboard -p semio-s-artifact-stdio-xlsx-base-fill`
- `cargo check -p semio-s-artifact-stdio-xlsx-base-canonical-edit -p semio-s-artifact-stdio-xlsx-base-cell-entry`
- `cargo check -p` of `-xlsx-base-drawings`, `-commands`, `-grid-window`, `-strict`, `-transitional`
- `cargo test -p semio-plugin-window-kits -p semio-plugin-window-kits-rich`
- `bun test` `🧮️cell-grid/✨️sparkline/sparkline.test.ts`, `🧮️cell-grid/🖼️figures/figures.test.ts`, `🧮️cell-grid/🖱️menu/menu.test.ts`
- `.venv/bin/python -I` on `ED/🖼️drawings/🧪️tests/🧵️structure.py`, `MU/✨️sparklines/🧪️tests/🐍️oracle.py`, `MU/🔷️shapes/🧪️tests/🐍️oracle.py` (each also takes a written
  `.xlsx`) and `🖱️ui/🧪️tests/🧫️fixtures/✨️sparklines/oracle.py`
