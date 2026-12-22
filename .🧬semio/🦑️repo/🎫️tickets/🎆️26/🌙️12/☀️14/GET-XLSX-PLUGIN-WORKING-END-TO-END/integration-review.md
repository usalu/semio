# 🔬️ Review of the merged stage `Z/integration` (2026-12-22)

Reading only: nothing was compiled and no test ran. `rustfmt` parses all 78 staged Rust files; every `include_str!`, `include_bytes!`, `#[path]` and `mod` target resolves against stage plus live tree. All fixes are in `Z/integration/tree`; the live tree is unchanged except this file.

`B` = XLSX base subset, `S` = `B/🧬️schema`, `E` = `B/✏️editor`.

## Defects found and fixed

| # | Defect | Effect | Fix |
|---|---|---|---|
| 1 | `Z/performance` registration steps 1–3 were not applied: `sheet_index` not mounted, `changed_rows` not mounted or called, `mod incremental` and the `XmlNode` import missing | `performance_laws` could not compile; row-local commit was dead code | Applied. `S/🔺️diff/🦀️.rs` and `B/📦️packages/🦀️rust/🦀️.rs` checked out into the stage |
| 2 | Step 4 (sheet index on) was open | Index unused | `render_sheet_grid` takes `&mut SheetIndex`; `render_indexed` takes `instance` and `revision`; base, Strict and Transitional `render_with_request_context` pass `Some(owner)` and the committed revision; `render_selected` passes `None, None`; two unit-test callers updated |
| 3 | `SheetIndex::build` lacked the worksheet identity check `XlsxVisibleCellCollector::new` makes | With the index on, a duplicate sheet name binds the grid to another part; `duplicate_sheet_name_cannot_bind_grid_to_another_part` fails | Same check added to `build` |
| 4 | Merge of formulas and performance: the editor now plans through `xlsx_recalculation_after`, which lacked the early return of `xlsx_with_recalculated_caches` | Every typed value in a workbook without formulas clones the snapshot again; no law covers this path | Same early return added in `S/🧬️mutations/🧮️recalculation/🦀️.rs` |
| 5 | `RANDARRAY` was the only shaped function in the registry without `arrayFormula` | Registry disagrees with `shape::supported`; no Rust behaviour depends on it today | Flag added in `🎛️functions/🔣️.json` |

`Z/formulas/registration.md`: every row is present in the merged files.

Files also in `stage-full` that changed here: base, Strict and Transitional `✏️editor/🦀️.rs`, the editor grid `🪟️main/🦀️.rs`, the editor unit tests. `stage.json` gained two bases (diff and package root).

## Not fixed

- **No host sends `localTime`.** Only `commands/workbook.rs` reads it. `recalculate` from the palette or F9 therefore arrives without a clock, and `TODAY`, `NOW`, `RAND`, `RANDBETWEEN` and `RANDARRAY` keep their caches (or stay uncalculated). Verified by search. Needs a host or framework decision on who supplies the local time.
- The Hub Office component descriptor (`🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/🔣️.json`) lists the workbook commands but not `recalculate`. It looks generated; regenerate it.

## Open doubts, most likely first

1. **`worksheet-cells` crate** (`S/🔺️diff/🪡️worksheet-cells/🦀️.rs`): it gains its first dependant with this stage. It compiles two mutation files through `#[path = "../../🧬️mutations/…"]` (lines 8–10, 37–39), so `MutationLeaf` derives their descriptors from a path containing `..`. By reading, the derive normalizes it.
2. **`E/⚡️sheet-index/🦀️.rs`**: never compiled and now on the render path. Watch the `RetireOwned` derives (lines 30–60, `SheetSession`) and the borrows in `window`/`row_stream`. Its cell revisions must equal the collector's; `an_indexed_window_matches_the_addresses_and_rereads_nothing` checks two columns.
3. **Warnings as errors / lints**: unused imports were only screened by name. Trait imports make that screen noisy, so unused ones can remain.
4. **`S/🔺️diff/⚡️changed-rows/🦀️.rs:29-60`** skips `validate_authority` and checks only the patched and added rows. A rule that spans rows (duplicate row number or reference) would pass here and be refused on the general path. Not proven either way.
5. **Bulk cache follow-ups**: two or more caches on one sheet are now one `ReplaceCells`, no longer several `SetCell`. Tests found that assume `SetCell` use a single follow-up; store-backed laws were not all read.
6. **F9 and array formulas** (`S/🧮️calculation/cursor.rs:85-92`): `advance_array` ignores `recalculate_all`. Volatile arrays are still re-evaluated because they are never "unchanged"; only missing caches of stable arrays stay missing.
7. **Partly read**: the larger test bodies, number-format fixture data and the TypeScript, proto and GraphQL mirrors.
