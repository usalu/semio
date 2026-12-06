# XLSX 3-D references after worksheet moves

When a worksheet moves across the opposite endpoint of a local 3-D reference, the sheet mutation now replaces the moved endpoint with its adjacent original member of the interval. A one-sheet remainder is emitted as a single-sheet reference. Interior moves and endpoint moves that do not cross preserve formula text and recalculate against the new workbook order. The existing lexer preserves string literals, external workbook references and ordinary worksheet references while looking for 3-D ranges. [Microsoft 3-D reference move rules](https://support.microsoft.com/en-us/excel/create-a-reference-to-the-same-cell-range-on-multiple-worksheets)

The related formula parser now uses zero as the first column and accepts whole rows and columns in qualified single-sheet references. This supports a 3-D whole-column span after collapsing it to a single worksheet. The dependency-edit law now obtains A1 through the workbook's own coordinate parser.

The schema-neutral move fixture covers both crossed endpoints, an interior move, an endpoint moved inward, reversed text order, an adjacent span collapsing to one sheet, a whole-column collapse, and a formula containing both a string and an ordinary worksheet reference. The registered product law applies each vector in both ECMA profiles, projects the saved cache value through the XLSX snapshot, and asserts exact undo and redo. All eight vectors passed the independent OpenPyXL worksheet ordering, reference tokenization and save/reopen check. Those results are verified in the [oracle script](check-xlsx-sheet-move-oracle.py).

Rust compiler syntax parsing passed the five changed files. Scoped source limits reported zero overages. Vocabulary is at 3,996 of 4,000 active lines. The focused Rust harness compiled the live formula parser, calculator, array evaluator and rewrite module against the fixture witnesses. All 12 calculation cases and all eight move cases passed. The full calculation and formula-mutation run captured seal `1d1ec5133f79`. The move planner, rewriter, parser, both registered law sources and the neutral move fixture match the live checkout byte for byte. Its runtime result is pending. The earlier calculation job was cancelled in the queue because its seal predates the corrections to whole-range column bounds and the A1 test coordinate.

## Browser acceptance

The managed matrix now includes `sheet-span-move` for both ECMA profiles. The browser case invokes the registered `moveSnapshotValue` action with its documented `from` and `path` arguments, checks worksheet order, and saves after move, undo and redo before reopening the saved workbook. The package oracle checks the intact input cells, sheet order, rewritten expression and numeric cache. It also compares the move and redo ZIP payloads.

All 27 selected inputs passed their profile schema checks (14 Strict and 13 Transitional). Package controls in both profiles verified the original state, accepted the moved formula with cache 8, and rejected the same formula carrying stale cache 10. TypeScript transpilation passed. The Office component publication remains live, and the browser has yet to exercise this case against the current source.

## Publication-source check

The browser acceptance gate now explicitly requires the MoveSheet leaf, the scalar calculator, the shared-formula rewriter, the formula vocabulary, and its content scanner in the component's source inventory. The current published core was rejected: the gate recognized all five required paths and detected changed hashes for the calculator, shared-formula rewriter, formula vocabulary and content scanner. In total the older core had 60 changed and five missing XLSX inputs. Its inventory contained every required path, so this is a freshness failure.

## Native suite interruption

The combined `calculation_laws` and `formula_mutation_laws` process on seal `1d1ec5133f79` exited 137. The repository reported a host memory-warden SIGKILL while Cargo was compiling dependencies. Neither registered suite reached its assertions. The focused real-module results remain separate evidence. The 256 MB focused run for the newer parser is still queued, while the managed Office driver and the dedicated classifier target remain active.
