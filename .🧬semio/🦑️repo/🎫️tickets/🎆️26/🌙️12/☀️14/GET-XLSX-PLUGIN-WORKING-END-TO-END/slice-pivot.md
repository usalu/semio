# Slice: pivot tables (2026-12-23)

Stage `/private/tmp/claude-501/s/120007659144/scratchpad/feat-pivot` (`tree/`, `base/`, `registration.md`), built on
`Z/integration-8/tree` over live. The stage sits in a session scratchpad: land or copy it before a cleanup.
**No Rust was compiled or run. No TypeScript check, no browser, no Excel.**

`B` = XLSX base subset, `P` = `B/🧬️schema/🔄️pivot`, `E` = `B/✏️editor/🔄️pivot`.

## Design

| Part | Content |
| --- | --- |
| Model (`P`) | `definition` (what the panel edits), `cache` (items, records, date grouping), `source` (stepped reading), `compute` (stepped aggregation), `layout` (cells and `rowItems`/`colItems`), `write`/`read` (the three parts), `plan` (change set), `operations` (panel edits, drill-down) |
| Result | Ordinary cells (inline strings, numbers, errors, cell formats) plus `pivotTableDefinition`, `pivotCacheDefinition`, `pivotCacheRecords`, relationships and `workbook/pivotCaches`. The viewer shows the stored cells |
| Mutation | One leaf `change-pivot-table`: sparse part edits guarded by fingerprints, added and removed parts and relationships with positions. Its inverse is the same leaf. The job computes, applying is cheap |
| Gesture | Change plus recalculation follow-ups (plus `insert-sheet` for a new sheet, `create-table` for drill-down) in one `Emit`, so one undo |
| Preservation | Unknown attributes and children of the existing definition, cache fields and pivot fields survive; `formats`, `conditionalFormats`, `chartFormats` are dropped only when the axes change |
| Job (`E/job.rs`) | load or read, aggregate, arrange, write and recalculate in steps with progress and cancel (see the third pass) |
| Panel (`E/view.rs`) | tree with areas Fields, Filters, Columns, Rows, Values (drag and drop; row menus for keyboard), selects and toggles for layout, subtotals, totals, sort, grouping, items, aggregation, show-as, format, caption; Escape closes; en/de |
| Reuse | `GROUPBY` accumulator moved to `calculation::accumulator`; data-region cells and tables, cell-format style writer, sheets job shape |

Built: create from range or table onto a new or existing place; recognise the pivot under the selection; rows, columns,
values, filters; sum, count, average, min, max, product, count numbers, stddev, var; percent of total, row, column;
number format and caption per value; subtotals, grand totals, compact, outline, tabular; label and by-value sort, item
filter; year, quarter, month grouping; refresh; drill-down; delete; Strict namespaces and relationship types; Strict and
Transitional editors register the same job.

## References (second pass)

| Gesture | Behaviour |
| --- | --- |
| Duplicate sheet | Pivot tables are copied with a new part path and a unique name and share the cache (they were dropped before) |
| Delete sheet | Its pivot tables go, and each cache with its last table, in one undo step; a pivot elsewhere that read the sheet stays |
| Rename sheet | `worksheetSource sheet` follows (existing reference rewriting) |
| Move sheet | Sources name sheets, so nothing changes |
| Rename table | `worksheetSource name` follows |
| Insert or delete lines, source | The source `ref` grows, shrinks or moves (existing) |
| Insert or delete lines, report | It moves; a cut through the report or its filter rows is refused; deleting all its lines deletes the pivot table |

The first four rows rest on the laws in `E/🧪️tests/🔬️references` (with `🧫️fixtures` `references`), which have not run.

## Schema order

The repository holds no SpreadsheetML XSD (searched the tracked files and the tree; the only XSDs are gbXML, a task schema and
two D-Bus ones). `P/🧪️tests/🧫️fixtures/🔢️schema-order.json` states the child order, occurrence, required attributes and counts
of the pivot parts and the workbook from ECMA-376, from my knowledge of the standard, not from a copy of it.
`🐍️schema-order.py` checks XLSX files against it. It found one defect by reading the table against the writer:
`webPublishing` was missing from the workbook order used to place `pivotCaches`; fixed.

## Report protection, table conversion, deleted sources and steps (third pass)

**Report cells.** The refusal sits in `cell_rules` (`refuse_locked`, code `stdio.xlsx.pivot-report`, en/de), so typing,
confirmed invalid entries, array formulas, clear, paste, cut, fill, replace all, delimited import and linking an empty cell
go through it. Three gestures do not name single cells and call it separately: merge (`sheet-view`), automatic spill, and
sort/create table/resize table (`stdio.xlsx.data.pivot-overlap`). Formats, sizes, notes and unmerge stay allowed. A clear
selection that covers a whole report (filter rows included) deletes the pivot table and clears the rest of the selection in
the same undo step; on a protected sheet it is refused. Line insert/delete and sheet gestures keep their own rules.

**Convert table to range.** Caches that name the table now name `sheet` and `ref` (header and data rows, without totals),
in the same gesture as the formula rewriting.

**Deleting the whole source** stays refused, now with its own message (`stdio.xlsx.lines-pivot-source`): a PivotTable needs
its source. Evidence looked for: `soffice`/`libreoffice` are not installed on this machine (`which`, `/Applications`), so
LibreOffice's behaviour was not observed; I know of no rule in ECMA-376 for a source that no longer exists. Excel's
behaviour was not observed either.

**Steps.** Each step is bounded in records or rows, reports progress and can be cancelled.

| Work | Per step |
| --- | --- |
| Read the source | 2,000 rows (the row index is built once; before, every step indexed the whole sheet) |
| Load the stored records for a panel edit or drill-down | 5,000 records |
| Aggregate | 5,000 records |
| Arrange the report | one field's item order, then 2,000 report rows, then one filter field |
| Write the report cells and the worksheet difference | 2,000 rows each |
| Write the cache records | 5,000 records |

Applying the change no longer copies every part of the workbook (`ChangePivotTable::forward` composes on an empty shell).
Recalculation runs only when a formula may read the report sheet (`P/dependents.rs`).

**Still one step each, linear in the size of the data, not split:** starting a job (parsing the cache definition); building
the cache after the last row; opening the writer (collision check, style sheet, copy of the report worksheet); the last
write step (cache definition, table definition, fingerprints and part differences); the drill-down table (it applies the
change to a copy of the workbook); and recalculation when a formula reads the report, because the shared recalculation
(`xlsx_recalculation_after_in`) is not resumable. So "a source of 100,000 rows never blocks" is met for the row and record
passes, not for these. No timing was measured. The panel render reads only the cache definition, never the records.

## Verified

Run again on 2026-12-23 after the third pass:

- `python -I P/🧪️tests/🐍️oracle.py`: 9 cases agree. It aggregates with pandas, lays out and spells the parts itself, and
  openpyxl 3.1.5 loads each package, reads the pivot, saves and reloads it. This checks the fixture and the part format the
  Rust is meant to write, not the Rust. The layout half mirrors the same Excel rules by the same author; only the
  aggregation is third-party.
- `🐍️schema-order.py` on the 9 packages the oracle builds: 27 pivot parts, 0 errors; its 7 planted faults are rejected.
  No Rust-written workbook has been checked.
- `compile-rules-check.py` on integration-8 plus this stage: 0 errors, 42 notes. Source limits of manifests that exist only
  in a stage are not measured by it.
- All 51 staged `.rs` parse with `rustfmt`; staged JSON parses; longest path 139; the pivot crate with its leaf is 3,421
  lines and 167 KB (limits 4,000 and 256 KB), the panels crate 1,135 lines.

No test of the third pass has run, and it has no third-party oracle: refusals and the source rewrite are only in Rust laws
(`E/🧪️tests/🔬️cell-writes`, fixture `cellWrites`), which also fail to compile if a new editor command is not classified.
The array formula commands are covered there through `refuse_locked`, not through the editor's dispatch.

## Unverified

- All Rust: types, borrows, derives (`MutationLeaf`, `CanonicalJsonTree` on the new payload), job and UI builder
  contracts, every law.
- Excel opening the file without repair. Part layout and attribute rules (`firstHeaderRow`, `rowItems`, grouped date
  fields, `sharedItems` flags) come from ECMA-376 knowledge; openpyxl does not validate schema order.
- TypeScript mirror types; the host forwarding tree drop payloads and explicit toggle `value` arguments from a window body.
- Publication footprint of a change for a large source (the records part travels in the mutation).
- That applying the part list changes to the content-free shell is accepted by `apply_diff_cold`.
- The stepped writer and layout reproducing the one-shot results (same code path, run through by the existing laws, not run).

## Limits

- Refused as unsupported (the stored result stays; the panel says so and can still delete): external,
  OLAP and consolidation sources, defined-name sources, calculated fields and items, numeric and discrete grouping, day
  and time grouping, custom subtotal functions, other show-as modes, values on rows.
- The blocking steps listed above.
- A report cannot be moved by cut and paste (Excel can).
- The field list and item list are paged; no item search; no manual item reordering (a file's manual order is kept).
- The grid does not render the pivot table style; column widths are not fitted.
- A pivot that shares its cache gets its own cache when changed. Pivot charts and slicers are untouched.
- Text items ignore case, as Excel does.

## Cargo packages and targets (manifest `X/Cargo.toml`, after merging)

| Package | Targets |
| --- | --- |
| `semio-s-artifact-stdio-xlsx-base-pivot` | `--lib` (`SEMIO_XLSX_PIVOT=<dir>` writes workbooks; then `🐍️oracle.py <file>…` and `🐍️schema-order.py <dir>`) |
| `semio-s-artifact-stdio-xlsx-base-sheet-panels`, `-base-sheets`, `-base-line-edit`, `-base-data-region` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base-cell-entry`, `-base-clipboard`, `-base-cell-edit`, `-base-fill`, `-base-delimited`, `-base-annotations`, `-base-data-panels` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base-pivot-panels` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base-calculation` | `--test array_calculation_laws`, `--test calculation_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-mutations` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base-commands`, `-base-grid-window` | `cargo check` |
| `semio-s-artifact-stdio-xlsx-base` | `--test mutation_laws`, `--test editor_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-strict`, `-transitional` | `cargo check` |

## Review findings 14-16 (fourth pass, in `features-large/tree`)

Edited: `B/🧬️schema/🔄️pivot` and `B/✏️editor/🔄️pivot` only. The `feat-pivot` stage above is now outdated.

| Finding | Now |
| --- | --- |
| 16 errors | A source error appears in every total over it (not in the two counts); percent shares carry it on |
| 16 formulas | The job reads formulas without a stored result through `missing_values`, as the grid does; one that cannot be calculated refuses with `stdio.xlsx.pivot-uncalculated` |
| 14 | Percent of parent row, column and total are read, written (`x14:dataField pivotShowAs`), computed and offered in the panel with a base field |
| 15 | Label filters and one value or top filter (count, percent, sum, top or bottom) are applied; the `filter` elements are kept |
| Cleaned column | Unused items of a kind no record holds are dropped, so date grouping works again |

Refused by name before any change (`stdio.xlsx.pivot-unsupported-*`, one code and en/de message each): other value
displays, population deviation and variance, date filters, several value or top filters, filter wildcards, label filters on
numbers, value filters over error totals, non-worksheet sources (also `r:id`), calculated fields and items, other grouping
(also custom bounds), custom subtotals, subtotals at the bottom, values not last on columns, custom captions and empty or
error texts, collapsed items, shown empty items, blank lines, repeated labels, multi-column report filters, totals with
hidden items, hidden headings or merged labels, AutoShow, sort by one column, mixed row layouts, data field extensions.
Cell and chart formats that an axis change would drop now refuse that change.

Also found and fixed: a refresh dropped the Years and Quarters fields of a grouped date (pruned before they were built);
moving a value field left sort-by-value pointing at the old position; removing a source column left those positions stale.

Verified: oracle 22 cases agree (13 new; pandas computes totals and top items, openpyxl reads the packages); schema-order
check on those packages 66 parts, 0 errors, 7 planted faults rejected; `compile-rules-check.py` on the stage 0 errors;
`rustfmt` parses both folders; the pivot crate is about 3,620 active lines of 4,000.
**No Rust compiled or run**, so the new laws (unit: refusals from `🚫️refusals.json`, compaction; panels `🔬️source`:
formulas, grouping refresh, value moves) have not been seen to pass or to fail without the fix.

Open: the panel does not show or remove a stored label or value filter (removing the field removes it). The Excel semantics
of value filter order, percent and sum cut-offs and percent-of-parent blanks are from the specification and memory, not
observed in Excel. Calculating missing results is one blocking step.

Crate split (2026-12-23): the pivot crate was over the line limit. `🔄️pivot/🧮️model` is now `…-xlsx-base-pivot-model` (actions, definition, cache, compute, layout, operations, refusals); `…-base-pivot` re-exports it, so consumers are unchanged. Errors without a file form are read as `#VALUE!`.

Stepped array design (pivot, 2026-12-23; overlay P/feat-stepped-arrays over features-large):
1. An array expression compiles to an element program; a large element-wise one (over 1024 cells) is evaluated 512 elements per step (`Working { done, total }`); shaped functions stay one step, at most 1024 cells.
2. Cancel = drop the cursor; progress = `done`/`total`. Synchronous callers and drafts keep the 1024-cell bound.
3. Next: `XlsxRecalculationRun` (advance -> Working | Done) over the cursor, ending in `finished()`; `xlsx_recalculation_of` and `local_results` loop over it.
4. Then: a stepped creation command above 1024 cells with the checks of today (locked cells, table entry, full recalculation) on that run.
5. State: only 1 is written, not compiled; 2 holds for the cursor alone; 3 and 4 are not started.
6. Rebased on the raised array limit: chunking starts above 2048 elements; synchronous evaluation now takes any array that fits 64 MiB.

Stepped work, hand-off state (pivot, 2026-12-23):
- `P/feat-stepped-arrays` predates the whole-column clipping, the single-cell plain-function arm of `expression` and the distribution split; rebase by re-running `P/fix/w.py` and `P/fix/x.py` after porting those into `elements.rs` (`compile` needs the same single-cell arm).
- Not written: `XlsxRecalculationRun`. `calculated()` in `🧮️recalculation` pulls its inputs through a closure and drains `affected_array_formula_evaluations_in` and `recalculate_in_environment` to the end; the run has to hold the cursor and the inputs between steps, end in `finished()`, and be what `local_results` loops over.
- Not written: the stepped creation command. `create-array-formula` runs the default one-shot reducer; the retained `XlsxArrayCreationCommandWork` lacks today's checks and is not the base to reuse.

Known limit (circular references): each cycle is iterated on its own, after the cycles it reads; Excel iterates the whole sheet together, so results can differ where the iteration limit stops it.
Large dynamic arrays: undoing the removal of an array with more than 1,024 stored members restores anchor, formula and size marked `ca="1"`; members are calculated on display and export, so volatile functions (RANDARRAY) show new values after undo, as Excel after recalculation. Arrays we cannot calculate are not replaced.
One-cell `{=F(range)}`: `signatures.json` holds parameter names only, not whether a parameter is scalar, so no rule is derived; the listed single-argument functions take the first element, others stay uncalculated.
With the stepped creation command: remove `#[ignore = "second landing: stepped arrays"]` from registered_array_cancel in mounted-store/cancellation.rs (added by aafa010367e528522).

## Packages outside the XLSX workspace (pivot, 23 December, by reading; nothing built)

| Packages | Referenced by | Needed for stepped creation | Decision |
|---|---|---|---|
| base-retained-insert, -retained-inverse, -retained-remove, -replacement-revision, -worksheet-authority | only each other and orphaned source files | no | deleted (`stage.json` deletes) |
| base-worksheet-source, -worksheet-read, -workbook-source, -workbook-formulas, -reference-work, -direct-work, -destination-work, -range-cache, -sparse-apply, -numeric, -anchor-revision, -viewport-index | only each other and orphaned source files (`array-creation-work.rs`, `array-command-job.rs`, `array-anchor-work.rs`, `retained-source.rs`, …) | no: in `features-large` the retained creation was already unmounted, and it lacked today's checks; stepped creation is to be written on a resumable recalculation run | deleted, with their laws, fixtures, the orphaned sources and the `viewport-index.py` generator |
| stdio-xlsx-test-oracle | the oracle registry `🔮️oracles/🔣️.json`; its own `[workspace]`, excluded by the `**/🔮️oracles/**` rule | no | kept as it is: an oracle provider, not a product package |

The member package `↩️retained-inverse/🟰️eq` and the two files it reads stay. No package became a new member. Every deleted file was unchanged in the live tree against the stage base or HEAD.

## First run of laws-B4 (build 11:58), pivot agent's share
- grammar_conformance_law, native_grammar_describes_the_actual_owned_fields: schema fault. The snapshot grammar lacked the source-member list and the optional per-part XML tree; grammar updated.
- complete_literal_native_file: outdated literal (no line-step list); added the empty list to text, binary and the TypeScript literal law.
- relational_owned_requests_match_actual_allocator: product fault. XML reconstruction did not admit the page `From<Vec<XmlNode>>` allocates for a child list (80 bytes); it now admits XmlChildren::build_bytes. Lists over 64 nodes are covered by the formula but by no law. [BACKING] print removed.
- implicit_worksheet_coordinates_edit_and_undo_without_moving_siblings: outdated law. An edit without formulas also emits update-formula-results with the changed areas (no results); the law now expects both.
- array_creation_matches_independent_group_and_undoes: outdated law. Export now writes computed values of unstored array members; the law expects 3, 6, 9 in the reopened file and reads them with calamine too.
- 13:41 run: array law then failed on the absent cell B3 (law fault: it now supplies its own unreferenced cell) and the implicit-coordinate law on the structured insert, which emits the same second mutation.
- Not run since these changes; the TypeScript codec and laws were not run either.

## After the reboot of 18:30
- Rebuilt features-large checked: XmlChildren::build_bytes, its admission in the XML reconstruction, the grammar, both law fixes and the removed prints are present. One gap: the TypeScript literal law lacked the list added for named shared strings; fixed (four lists, nine bytes).

## Stage xlsx-work/stages/calculation-split (not applied, not compiled)
- Apply after halves A and B are green: first `python3 -I stages/calculation-split/tools/split.py` (regenerates tree/ and stage.json from base + features-large, asserts every edit), then `tools/measure.sh` (repo source counter).
- Moves: environment types to 🧭️environment (package calculation-environment); widths, Roman numerals and the pattern engine to 🔤️text/🔠️forms (package text-forms); the literal draft evaluator to 🔍️draft-preview/🔢️literal (package literal-draft, depends on calculation; editor and calculation laws import from it).
- Calculation: 11,419 lines / 598,876 bytes before (limits 11,264 / 589,824), 10,467 / 547,286 after (7 % below both, not the 10 % aimed at). Next candidate if more room is wanted: complex numbers, which needs a refusal type of its own like the distributions.
- Cargo.lock edited by the script; `--locked` in the next build proves it.
