# Typing speed: one committed cell, 2026-12-22

Stage `Z/typing-speed` (`tree/`, `base/`, `registration.md`, `editor.patch`), on `integration-6`. Not landed.
**Nothing compiled, run or timed.** rustfmt parses the 8 `.rs` files; the fixture parses. `B` = XLSX base subset, `E` = `B/✏️editor`.

**The goal is not reached.** One keystroke still costs work proportional to the sheet. This stage removes the passes that needed
no new architecture.

Symbols: `C` cells of the sheet, `R` rows, `K` cells per row, `S` shared strings, `F` formulas.

## Trace (integration-6 source; line numbers approximate)

Read from the source. Sizes of the effects need measuring.

| Step | Where | Proportional to the sheet | Now |
|---|---|---|---|
| Plan: current value | `E/🦀️.rs:918` `prepare_selected_worksheet` | `O(C)` every value parsed, `O(S)` table validated | **removed** |
| Plan: typed-entry cell state | `E/🔢️typed-entry/🦀️.rs:266` | `O(R)` row map, `O(S)` string copies | **removed** (vacant cell still `sheet_layout`, `O(R)`) |
| Plan: table follow-ups, no table | `E/🗃️data/tables.rs:200` → `locate` → `xlsx_worksheet_address` | `O(C)` hash of `sheetData` | **removed** |
| Plan: address of an existing cell | `…/🧭️cell-address/🦀️.rs:1015` | `O(R)` row headers hashed | open (defines the revision) |
| Plan: address of a vacant cell | same file `:979` | `O(C)` hash | open (defines the revision) |
| Plan: array groups | `E/🦀️.rs:900` `xlsx_array_groups_in_part` | `O(C)` scan | open |
| Plan: protected sheet | `E/🛡️cell-rules/🦀️.rs` `SheetGuard::of` | `O(C)` maps | open (protected sheets only) |
| Recalculation, no formula | `…/🧮️recalculation/🦀️.rs` `has_formula_cells` | `O(C)` scan, no allocation | open |
| Recalculation, formulas or tables | same, `recalculated_from`, `apply_sequence` | `O(workbook)`: clone, 2–3 projections, index; `u` changed caches | open |
| Validated entry or formula rule | `E/🛡️cell-rules/🦀️.rs:455` | `project_workbook` | open |
| Store commit | framework `apply_diff_cold` callers (`🏪️store/📬️paged-one-item/❄️cold-apply`) | whole snapshot clone, `O(workbook)` | open (framework) |
| Row-local apply: order check | `B/🧬️schema/🔺️diff/⚡️changed-rows/🦀️.rs` `keeps_order` | `O(R)` vector | **removed** for replaced rows; row insert or removal keeps it |
| Row-local apply: string cell in the row | same, `shared_string_count` | `O(S)` count | open |
| First window of the new revision | `E/⚡️sheet-index/🦀️.rs` `SheetIndex::build` | `O(C+S)`: projection, masters, sheet revision, array groups, strings, layout | open |
| Render around the grid | `E/🪟️…/🪟️main/🦀️.rs` `Appearance`, `decoration`, `sheet_objects`, header filters, summary | not traced to the bottom | measure |
| Window records | data grid | one leaf per row, only changed leaves are sent; all window rows are rebuilt (viewport-bounded) | met for sending |

## What is changed

- `read_cell`: finds the row by its header and the cell in it (`O(R + K)` headers, no allocation per passed row unless a row
  declares a namespace) and materializes that cell and its one shared string. A dependent shared formula still reads the sheet
  to find its master.
- Behaviour: typing no longer refuses with `projection-invalid` because some *other* cell is malformed.

## Why the rest stays

No derived data was added to the snapshot, and rows carry no stored revision. Both need decisions that reach outside this lane
and that I would not write without a compiler:

1. **Derived data with the snapshot.** A field on `XlsxSnapshot` touches its value, retained-clone, projection, SQLite and binary
   codecs and every apply path. The store still clones the whole snapshot per commit, so the XML tree needs shared rows
   (`Arc`) as well, or the clone stays `O(workbook)`.
2. **Revisions per row.** The vacant-cell and worksheet revision is a hash of all of `sheetData`. Combining row hashes instead
   changes every revision value, the resumable cursors and the conformance rows. With it and (1), the array groups, formula
   presence, extent, strings and index could be updated from the changed rows.
3. **Dependency graph.** Needs (1): planning receives only the snapshot.

## Laws (`B/🧪️tests/🔬️performance/typing.rs`, unrun)

| Law | Fails when |
|---|---|
| random edits and undo (200 steps: set, insert vacant, remove) | `read_cell` differs from the full projection or calamine, or undo does not restore each snapshot |
| reading one cell | allocations grow from 1,000 to 100,000 cells (number, shared string, vacant) |
| `benchmark_edit_latency` (ignored) | asserts nothing; prints time and allocations per stage at 1,000, 10,000, 100,000 cells |

The count law covers the read step only, not the whole keystroke, which still grows. Not covered: row and column insert and
delete, paste, incremental-equals-rebuild (nothing is updated incrementally: the index is rebuilt per revision).

## Targets

Manifest `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`, package `semio-s-artifact-stdio-xlsx-base`:
`--test performance_laws`, `--test editor_laws`, `--test mutation_laws`, `--lib`. Benchmark:

```
cargo test --release -p semio-s-artifact-stdio-xlsx-base --test performance_laws benchmark_edit_latency -- --ignored --nocapture
```
