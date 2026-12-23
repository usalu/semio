# XLSX test run on integration-8, 2026-12-23

Native runner (`xlsx-native.sh`), overlay `/Users/ueli/.l/3f08/st-agent-0305dd`, five packages per group.

## State

- Compile: all 25 packages, test targets included, pass `check --tests` (exit 0, 04:02).
- Tests: group 1 ran. Group 2 was terminated while compiling (exit 143). Groups 3-5 were not run.
- No fix below has been compiled or run since it was made.
- Further integration-8 groups are on hold; the merged stage `features-large` takes the build slot.

## Counts

| Group | Packages | Passed | Failed | Ignored |
|---|---|---:|---:|---:|
| 1 | `xlsx`, `-base`, `-base-calculation`, `-base-vocabulary`, `-base-shared-formula` | 562 | 32 | 2 |
| 2 | `-base-mutations`, `-base-commands`, `-strict`, `-transitional`, `-base-cell-value` | not run | | |
| 3-5 | remaining 15 | not run | | |

Group 1 has 42 suites and 28 distinct failing tests (`formula-laws` runs in two packages). Counts per package are not split: the log orders results by target, not by package.

## Product defects found and fixed

| Defect | Fix |
|---|---|
| Undo of remove-sheet shifted `activeTab` and `firstSheet` by one | `remove_sheet_plan` records metadata nodes that re-insertion would disturb (`canonical-edit`) |
| Undo of insert-sheet left references to the new name as `#REF!` | insert-sheet inverse goes through `sheet_plan` and restores differing places (`recalculation`, `kinds/sheets.rs`) |
| Workbook builder wrote padded shared strings without `xml:space="preserve"` | one string-item builder for `is` and `si` (`construction`) |
| 8 mutation payload schemas did not resolve, so history editing could not open them | declared widgets, English and German labels |
| `create-array-formula` grammar, text cases, Gherkin vectors and TypeScript union lacked the required `dynamic` | added |

## Changed expectations

| Law | Old | New | Source |
|---|---|---|---|
| typed sheet changes on arrays (renamed `..._recalculate_arrays_...`) | caches cleared | 4 and 5; `#REF!` after removal | Excel: a rename or move keeps values, a removed sheet gives `#REF!`, a single array result fills the range. No independent evaluator installed |
| manual-mode cache clearing | `SQRT` as unsupported formula | `CUBEVALUE`; expected values unchanged | `CUBEVALUE` needs an OLAP connection |
| ordinary array edit refusals | `SEQUENCE(A1)`, `1+SEQUENCE(2)`, `FILTER` | `RANDARRAY` without a clock | the spill fixture requires `SEQUENCE(A1,3)` and `FILTER`; `formula-coverage.md` |
| inline-text cases | `space: null` | `space: "preserve"` | openpyxl 3.1.5 writes it for padded and whitespace-only strings |
| logical construction | compared trimmed text | exact text | same |
| German formula draft | `=TEXT(A1,0)` | `=TEXT(A1;0)` | German Excel argument separator |
| native edit extent | `set-cell` limited to 2 work items | maximum work items | `set-cell` authors array plus cache |
| paste placement | disjoint picks D4, C6 | solid D4, C4; same expected position | Excel pastes at the top left of the selection |
| `AGGREGATE` fixtures | `recalculate_workbook` | environment with row visibility; expected values unchanged | product callers always pass it; `SUBTOTAL` law does |
| array-create driver law | ended on `NeedBudget` | ends on `Complete`; all driver loops step-bounded | `advance(1)` repeats `(0, Complete)` |

## Test build fixes

- Dev-dependencies and lock entries for `calculation`, `shared-formula`, `vocabulary`.
- `performance_laws` counts allocations through the shared test allocator instead of declaring its own.
- `rewrite_sheet_references` fourth argument, `xlsx_worksheet_address` import, `unwrap_err` without `Debug`.

## Python oracles (`python -I`, on a copy of the overlay, before the law fixes)

All ran and agreed, except that two need an argument: line edits (4 of 4 cases agree when given the fixture) and the print PDF oracle, which was not run because no law wrote the PDF. The scene-paging script reads standard input and was not evaluated. Fixtures changed afterwards (text cases, inline text, cell presentation, Gherkin) have no Python oracle.

## Open

- Shell archive loads fault after about 4,000 turns; the law prints no fault text.
- Retained-turn grant refusals (calculation properties and relationship publication reopen). Those preparation routes are still mounted in `features-large`.
- `mounted_store`: array transaction, array cancel, array creation emission, array edit reopen (`history.operation.preparation-exceeds-grant`), dense cut and `SUMPRODUCT` caches not recalculated. The merged stage replaced several of these paths; rerun there.
- Clipboard capacity never settles in integration-8: one 1,179,648-byte sibling vector against a 1,048,576-byte close grant. `features-large` pages XML children (64 per page), so it is dropped here.
- One-cell commit allocations grew from 951 to 2151. The same counting law is in `features-large`; integration-8 unchanged.
- Whether paste cost grows with the square of the cells is unknown: one size measured (16,384 cells, dispatch 16.6 s, archive reopen 423 s).
- Product driver loops have no no-progress check; `validate_array_vacancy` is safe only because it grants `usize::MAX`.
- Manual calculation mode: caches that cannot be computed are cleared and no calculation on load is requested; Excel would keep the stale value.
- Later stages `next/*`: `restore-data-region` has a `lines` union without UI labels.
