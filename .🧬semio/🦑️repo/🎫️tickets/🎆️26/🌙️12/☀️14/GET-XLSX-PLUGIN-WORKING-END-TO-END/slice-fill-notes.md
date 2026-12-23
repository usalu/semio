# Fill, notes and hyperlinks (grid lane), 2026-12-22

Stage `Z/fill-notes` (`tree/`, `registration.md`, `stage.json`). Land `Z/integration-2`, then `Z/styles-2`, then this. **No Rust compiled, no TypeScript
typecheck, no DOM test, no browser, Excel not tried.** `B` = XLSX base subset, `P` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Built

Fill (`B/✏️editor/🖌️fill`)
- Fill handle: pointer drag (mouse, touch), arrows + Enter/Escape on the focused handle, Ctrl/Cmd on release toggles series, double click fills
  down along the neighbouring column. Drag into the selection clears the rest. Preview outline and live range text.
- Ctrl/Cmd+D and +R. Series: numbers (least-squares), dates (days, months, years, month ends), times, weekday and month names en/de, text with a
  trailing number; everything else repeats; formulas shift relatively; formats follow through `set-cell-formats` `paint`.
- Retained job: chunks of 2,000 cells through the paste planner, progress, cancel, one emit (one undo step), at most 100,000 cells.
- Refused with en/de text: merged cells, arrays, locked cells, too large. Filtered rows are skipped; manually hidden rows are filled.
- A paste repeats the copied block over a selection that is a whole multiple of it (cut pastes once; filtered rows skipped; 100,000 cells).

Notes and links (`B/🧬️schema/🧬️mutations/📌️annotations`, `📌️set-annotation`, `B/✏️editor/📌️annotate`)
- Mutation `set-annotation` (tag 39): comments part, VML shape, `legacyDrawing`, `<hyperlinks>`, relationships, content types. Inverse carries the
  inverse package diff and is admitted only if redoing it reproduces the current workbook.
- Panel above the grid: Shift+F2 note, Ctrl/Cmd+K link; add, edit, delete; web, mail, place in the workbook (`Sheet2!A1`, defined name).
  Linking an empty cell writes the text and the link look. Threaded comments are shown read-only.
- Cell indicator (corner triangle, underline), title, screen-reader text, status line.
- Links open only from the panel's Open button, via `Effect::OpenExternalUrl`, only `http`, `https`, `mailto`.
- Cut-and-paste moves notes and links with the cells. Sort, insert and delete already move the same stored data (other slices).

## Contract changes (domain neutral)

- `TableCellEdit.fill_action`; a grid table may bind `Trigger::Drop` (input `{sheet, ranges: "source[;destination]", value: ""|"toggle"}`).
- View description key `annotations`: `[row, column, flags (1 note, 2 link, 4 threaded), text]`, at most 32 in the window.
- `ArtifactEditor::paste_selection_emit` (default `paste_emit`); the clipboard producer calls it.
- Labels `ui.host.tableGridNote`, `…ThreadedComment`, `…Link`, `…FillHandle` (en, de).

## Files shared with other stages

- With `Z/integration-2`: `B/✏️editor/📋️clipboard/🦀️.rs`, `🪟️grid-window/🦀️.rs`, `🔎️find/job.rs`, `🗃️data/job.rs`, `🗺️sheet-view/🦀️.rs`, table kit `🦀️.rs`,
  grid view and description TS, both i18n files. My copies are integration-2 plus my changes.
- From live, in no other stage I read: `P/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs`, `…/🪟️surface/✏️artifact-editor-trait/🦀️.rs`.
- **Not staged:** the grid main window (integration-2 and styles-2 differ; a plain three-way merge of the two gives 10 conflicts, and `styles-2`
  lacks integration-2's filters and hidden rows). One line for it is in `registration.md` §5.

## Checks run

- `bun test …/🧮️cell-grid/🪣️fill/fill.test.ts`: 10 pass. Staged TS/TSX transpile.
- Oracles: fill series (19 cases, openpyxl dates + stdlib), grid fill (10, openpyxl), openpyxl workbooks for fill and annotations; the
  relationship and content types openpyxl writes for a note and links are the fixture the Rust law holds the output to.
- `rustfmt` parses the new Rust files (module files outside the stage are reported missing only).

## Unverified

- All Rust, including every law. Whether Excel opens the written parts without repair, and openpyxl on **our** output (needs a build).
- Fill handle, indicators and panel in a browser, on touch and with a screen reader; `mod+r`/`mod+d` against browser defaults.
- That `LongText` commits behave like text inputs; the `restore` JSON round trip of an `XlsxDiff`.

## Limits

- Excel differences: equal-sized merges and array formulas in the source are refused; no right-drag menu, growth series or custom lists.
- The format step, the paint and the final recalculation are one step each. Pasted tiles carry no formats (the clipboard packet has none).
- Notes are plain text: editing a rich one drops its runs; above 512 bytes read-only (delete still works); new notes have an empty author.
- The indicator is not clickable; touch opens the panel through the command palette. Threaded comments do not move with a cut.
- A range hyperlink moved by cut becomes one link per cell. The host's `window.open` route itself filters no scheme.
- wgpu has no cell grid, so none of this shows there.

## Targets

- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`--lib`: `editor::…::fill::tests`, `…::annotate::tests`; `--test editor_laws --test mutation_laws`)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-mutations`, `-p semio-s-artifact-stdio-xlsx-base-commands`, Strict and Transitional
- `cargo test -p semio-plugin-window-kits` and `-p semio-plugin-window-kits-rich`; `cargo check -p semio-plugin` (paste hook)
- `bun test P/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid/🪣️fill/fill.test.ts`; `@semio-tech/framework-renderer-react:test` and typecheck
  of it and `@semio-tech/ui-react`
- Python: `B/✏️editor/🖌️fill/🧪️tests/🐍️oracle.py`, `B/✏️editor/📌️annotate/🧪️tests/🐍️oracle.py`, `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🪣️grid-fill/oracle.py`
