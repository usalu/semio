# XLSX calculation fixes, 2026-12-24

Paths are below `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/`; `B` is `📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`. Every edit is in the stage `xlsx-work/features-large` and in `xlsx-next`. The live tree sources are unchanged.

## 1. Undo of an edit over large stored arrays is too large

Cause: `update_array_formula_plan` (cache write) and `replace_array_cells_plan` stated their change as a `Replace` of the whole `sheetData`. `restore-data-region`, the inverse of the stored results, inverts that diff and so carried the whole worksheet (the fixture's sheet is 2.8 MB of XML).

Fix: both plans state the sparse difference of the two `sheetData` trees. `node_diff` moved from `B/🧬️schema/🧬️mutations/🗃️data-region/xml.rs` to `B/🧬️schema/💡️inferences/🌿️xml-edits/🦀️.rs`, which `canonical-edit` can use; `data-region` re-exports it. The array law now names the operation and its size when an undo operation is too large.

## 2. Two recalculation laws

Both laws are kept as written. The failing programs were built at 07:56; `B/🧬️schema/🧮️calculation/dependency-chain.rs` was changed at 07:59 (not in this pass) so that the preparation of a chain no longer claims cells that the evaluator may not read (lookup areas, areas of conditional aggregates). A claimed cell that is never read looks like a cycle to a formula reading back, which the `SUMIF` fixture states. The product was wrong, not the law. Against current sources both laws pass without a further change. That this change also explains the seeded structural law is inferred from the build times, not traced. The behaviour of Excel itself was not checked in Excel; the fixture is backed by its Python oracle.

## 3. Opening a chain is quadratic

Measured with the new law (native debug), first window over a forward chain without stored results: 16.4 s and 9.3 M allocations for 512 links, 62 s and 35.7 M for 1,024.

Cause, from `sample` of that run (13,780 of 13,810 samples in `reads_volatile`): `WorksheetView::formula_cells(rows, columns)` visited every page of `sheetData` that holds a formula, whatever `rows` asked for, and computed each visited row's number. `reads_volatile` asks it once per link, so n links cost n × n rows. The stepped dependency index asks it per 1,024 rows.

Fix:
- `📰️xml/…/📸️snapshot/🌿️children/🧮️folds/🦀️.rs`: `XmlChildren::visit_range`; pages outside the index range are not entered.
- `B/🧬️schema/🗣️vocabulary/📇️sheet-facts/🔭️view/🦀️.rs`: `formula_rows` visits only the child range of the asked rows.
- `B/✏️editor/⚡️sheet-index/🦀️.rs`: `MAX_VOLATILE_SEARCH` bounds the search of a whole window, not of each cell, which could walk 1,024 links for every shown cell.

Law: `opening_a_forward_chain_without_stored_results_grows_linearly` in `B/🧪️tests/🔬️performance/typing.rs` (loading, head window, end window, typing the seed, head after it; 512 to 4,096 links).

## Verification

Run, native debug, through `xlsx-work/queue` (jobs 10 and 12 to 15; 12, 13 (first try) and 14 stopped at compile errors, of which the `HISTORY_NOTICE_LABELS` size and `calculated_kinds` visibility were fixed here and the missing `undoable` was fixed by the running rebase):

| Program (package `semio-s-artifact-stdio-xlsx-base`) | Built | Result |
| --- | --- | --- |
| `array_mutation_laws`, whole | 20:48 | 8 passed, 0 failed |
| `formula_mutation_laws`, whole | 21:38 | 70 passed, 0 failed |
| `performance_laws`, filter `chain` only | 20:48 | 3 passed, 1 failed |

Chain law, after the fix (milliseconds / allocations):

| Links | loading | head window | end window | typing the seed | head after it |
| --- | --- | --- | --- | --- | --- |
| 512 | 51 / 61,389 | 298 / 238,788 | 68 / 44,516 | 679 / 711,671 | 2 / 4,294 |
| 1,024 | 94 / 122,739 | 507 / 457,893 | 50 / 44,618 | 1,316 / 1,678,872 | 2 / 3,630 |
| 2,048 | 183 / 246,472 | 760 / 641,812 | 61 / 44,669 | 3,405 / 3,560,450 | 2 / 4,023 |
| 4,096 | 483 / 493,946 | 1,273 / 1,009,062 | 51 / 44,671 | 5,996 / 7,332,886 | 3 / 4,812 |

### Still failing

`editing_the_seed_of_a_forward_chain_grows_linearly` (existing law, chain with stored results; not one of the three laws): applying the planned mutations allocates 147,815 / 373,580 / 1,089,326 / 2,716,459 for 512 to 4,096 links, against a bound of 2.5 times per doubling (measured 2.53, 2.92, 2.49). Per mutation at 4,096 links: 635, 933,816, 720,737, 375,314, 373,982, 311,975. The first result batch costs about 230 to 290 allocations per link, the second adds a part that follows the links (read as the dependency index catching up with the marks of the first, not traced), each further batch is constant (about 375,000). By these numbers the growth is the number of batches stepping from 1 to 5 over the measured sizes, not a quadratic term; that is a reading of five sizes, not a proof. The law was left unchanged.

### Also changed, to get the programs to build and pass on the rebased overlay

- `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs`: `HISTORY_NOTICE_LABELS` declared 16 entries and listed 17.
- `B/✏️editor/🗃️data/columns.rs`: text to columns read the stored result of a formula. It now reads `calculated_kinds` (made public in `🗃️data/🦀️.rs`) first, and the file is listed in `👁️stored-reads.json` with the readers that do so. No law of its own was added for this behaviour, and the `🗃️data` laws were not run.
- `B/✏️editor/🗃️data/subtotal.rs`: the total formula is built in `total_formula`, so that the source law no longer takes the construction for a read.

### Not verified

- The browser (debug wasm) was not run: the 27 s / over 180 s opening is measured only natively.
- The TypeScript side, the other XLSX programs, `clippy` and `repo` lint were not run.
- No third-party oracle was added for the chain values; the law checks the values that arithmetic gives.
- The XML crate's own tests were not run for `visit_range`.
