# Slice 4: insert and delete rows and columns (2026-12-22)

Stage: `/private/tmp/claude-501/s/738254330466/scratchpad/structure`. `B` = xlsx `…/🪆️subsets/🧱️base`, `MU` = `B/🧬️schema/🧬️mutations`.
**Nothing is compiled or run in Rust.** Checked: rustfmt parses every staged Rust file; the openpyxl oracle agrees with all 4 fixture cases.
Registration (`registration.md` in the stage root) is required before anything builds or appears in the UI.

## Built

| Piece | File |
| --- | --- |
| Planner: one sparse diff over all parts; refusals with en/de text; restore | `MU/📐️line-edit/{🦀️.rs,worksheet.rs,parts.rs,xml.rs}` |
| Mutations `insert-lines` (tag 27), `delete-lines` (tag 28), each the other's inverse | `MU/➕️insert-lines`, `MU/➖️delete-lines` |
| Commands Insert/Delete Rows/Columns, en/de, `mod+alt+=` / `mod+alt+-` for rows; act on the selected cells or on `name, position, count` | `B/✏️editor/🎮️commands/lines.rs` |
| Laws and fixture; third-party replay | `MU/📐️line-edit/🧪️tests/🦀️.rs`, `B/🧪️tests/🧫️fixtures/↔️line-edits.json`, `xlsx/🔮️oracles/🔭️third-party-generators/↔️line-edits.py` |

One gesture for any number of lines is one mutation and one undo step. The inverse carries only the original nodes of changed parts; it applies only if redoing
the opposite edit on the restored workbook gives exactly the current one, so a stale undo is refused instead of overwriting another user's edit.
The forward mutation carries the worksheet revision; the conflict target is the whole document (positions change on every sheet).

Follows the edit: cells, row attributes, `cols`, dimension, views, selections and frozen panes, merges, formulas on all sheets (absolute, relative, whole row or column,
`#REF!`), shared formulas (kept when still one formula, otherwise expanded), array and spill refs, data tables, defined names (print areas and titles, filter range),
conditional formats and validations (re-anchored), x14 extension rules and sparklines, hyperlinks, AutoFilter and sort state, tables (growth, new named columns, shrinking),
legacy and threaded comments and VML note boxes, protected ranges, ignored errors, cell watches, page breaks, drawing anchors and text links, chart references,
PivotTable location and source, calculation chain (removed with its relationship when emptied), formula caches (recalculated, else calculate-on-load).
Inserted rows and columns take the style of the row above or column to the left.

Reference rewriting uses data-safety's `reference_transform` (their interface in `Z/data-safety/reference-transform.md`; its line arithmetic was already written there, so none is duplicated).
I first wrote my own interface file before theirs appeared, then removed it.

## Refused

| Code `stdio.xlsx.lines-…` | When | Why |
| --- | --- | --- |
| `bounds` | outside the sheet, zero count | |
| `pushed-off` | a value or formula would leave the sheet | Excel refuses |
| `array` | only part of an array, spill or data table changes | Excel refuses arrays. Excel allows inserting inside a spill; we cannot resize it reliably |
| `table-header`, `table-empty` | header row deleted alone, last data row deleted | Excel refuses / needs one row |
| `table` | a whole table (all its rows or columns) deleted | Excel allows it; removing the table part is not built |
| `structured-reference` | a formula names a deleted table column | Excel writes `#REF!`; not rewritten here |
| `3d-reference` | a 3-D reference over the sheet would be affected | cannot be adjusted for one sheet |
| `rule` | a conditional format or validation would need splitting | Excel splits; not built |
| `pivot` | a PivotTable or its source would be cut or lost | Excel refuses cutting the table; a deleted source is refused too |
| `unsupported` | custom sheet views, scenarios, data consolidation, smart tags, OLE objects, form controls, web publish items, unknown related parts or unknown positional elements, an x14 rule whose whole range is deleted | cannot be rewritten safely |

## Open

- **No progress or cancel.** Planning runs synchronously like every plain edit. Cost is linear but not measured: the command plans once to report a refusal, the store plans again for the diff
  and again for the inverse (which also applies it once); undo clones the workbook twice for its check. Wiring into a retained job is not done.
- **No row/column header menu** (grid lane).
- Chart and pivot caches keep old values until the application refreshes them.
- Text references (`INDIRECT("A1")`) are not rewritten, as in Excel. VBA is not touched.
- The mutation's English refusal text is what non-UI callers see; only the commands localize it.
- Strict and Transitional wiring is described, not written.

## Unverified

All Rust types and laws; the mutation-leaf descriptor and schema checks; that redo after undo and the `calcChain` removal restore exactly; tables, comments, drawings, charts,
pivots, shared formulas, frozen panes and page breaks have **no fixture** (only cells, formulas, merges, conditional formats, validations, hyperlinks, names and three refusals do).
Excel behaviour was taken from knowledge of the application, not checked against Excel or a cited page per rule, except the general
[insert or delete rows and columns](https://support.microsoft.com/en-us/office/insert-or-delete-rows-and-columns-6f40e6e4-85af-45e0-b39d-65dd504a3246) page (not re-read).

## Merge notes

- No file shared with `stage-full` is staged. All staged files are new.
- Registration touches files held by `stage-full` (`MU/🦀️.rs` and mirrors, `B/✏️editor/🦀️.rs`, Strict and Transitional editors, clipboard is not touched)
  and by `data-safety` (check `MU/🦀️.rs`).
- Depends on data-safety's `reference-transform.rs` and on `stage-full`'s `recalculate_after_edit_with_arrays`.

## Cargo targets

- `semio-s-artifact-stdio-xlsx-base-mutations` `--lib` (features `testkit`): `line_edit` tests
- `semio-s-artifact-stdio-xlsx-base-shared-formula` `shared_formula_laws` (data-safety's transform)
- `semio-s-artifact-stdio-xlsx-base-commands` and `semio-s-artifact-stdio-xlsx-base` `editor_laws`, `mutation_laws` after registration
