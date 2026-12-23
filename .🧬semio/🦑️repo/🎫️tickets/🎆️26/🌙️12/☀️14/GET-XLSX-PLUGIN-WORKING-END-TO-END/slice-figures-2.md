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

## Files

`files.txt` lists 27 new and 41 changed files; anchors and reasons in `registration.md`.

## Verified

- Python oracles (`-I`): sparkline scaling and splitting, sparkline cell geometry, shape reading and outlines; openpyxl loads a
  workbook with a written-form sparkline group (and warns that it drops the extension) and parses the shape drawings.
- `bun test` on a scratch copy: `sparkline.test.ts` and `figures.test.ts`, 23 pass.
- TypeScript strict typecheck of the seven renderer files through an overlay compiler host: no diagnostics.
- `rustfmt --check` parses every staged Rust file.
- `compile-rules-check.py` on integration-8 plus this stage, with limits: 0 errors.
- `integration-8-tools/hunt.py` (paths, names, traits, macros, orphans) on the same overlay: macro and orphan findings 0; its path and
  name candidates touching this stage are macro-declared names and enum variant declarations. It found two real errors (helpers
  `chart.rs` still used had been removed; a missing dev-dependency), both fixed.

## Unverified

- All Rust types, trait bounds and borrows: checked by reading only.
- The Rust laws (shapes, sparklines, `ED/🖼️drawings/🧪️tests/objects.rs`) have not run. `objects.rs` relies on the drawings
  fixture having numbers in B2:C4.
- Excel has opened nothing. openpyxl has not read a file written by this editor (needs a build); run the oracles with the file.
- Browser: panel node budget with the sparkline panel (24 selects and inputs), context menu placement, a sparkline painted above
  the cell text, screen reader output.
- Lock files of the workspaces that resolve the two new crates.

## Limits

- Presets drawn and offered: 14; others draw as rectangles and stay in the file. Adjust handles, gradients (first stop only),
  effects and theme colour modifiers (`lumMod`, `tint` on `schemeClr`) are ignored in display.
- One formatting per text box: size, weight, colour and alignment apply to all runs; editing the text keeps only the first run's
  formatting. PDF text does not rotate with its shape and does not wrap.
- Text is edited in the panel, not on the shape. Groups are displayed, movable and deletable, not edited; pictures and charts
  inside a group are dashed frames. Rotating does not swap the cell anchor as Excel does.
- Inserting or deleting rows and columns does not move sparkline references; copy, cut and fill do not carry sparklines.
- Date axis of sparklines is kept, not applied; hidden data is read like visible data.
- wgpu has no cell grid.

## Compile and test

- `cargo test -p semio-s-artifact-stdio-xlsx-base-shapes -p semio-s-artifact-stdio-xlsx-base-sparklines`
- `cargo test -p semio-s-artifact-stdio-xlsx-base-drawing-panels` (`object_tests`, `tests`)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-mutations`, `-p semio-s-artifact-stdio-xlsx-base-print`
- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`editor_laws`, `mutation_laws`)
- `cargo check -p` of `-xlsx-base-drawings`, `-commands`, `-grid-window`, `-strict`, `-transitional`
- `cargo test -p semio-plugin-window-kits -p semio-plugin-window-kits-rich`
- `bun test` `🧮️cell-grid/✨️sparkline/sparkline.test.ts`, `🧮️cell-grid/🖼️figures/figures.test.ts`
- `.venv/bin/python -I` on `MU/✨️sparklines/🧪️tests/🐍️oracle.py`, `MU/🔷️shapes/🧪️tests/🐍️oracle.py` (each also takes a written
  `.xlsx`) and `🖱️ui/🧪️tests/🧫️fixtures/✨️sparklines/oracle.py`
