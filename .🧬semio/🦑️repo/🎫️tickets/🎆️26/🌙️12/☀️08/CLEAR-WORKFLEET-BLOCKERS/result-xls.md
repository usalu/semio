# XLS: xlsx base crates unblock attempt (wave 12/13)

## Done
- Trait mismatch fixed (framework `RetainedMutationPreparation` has `*_demand` + `*_work_demand`, never `*_item_demand`): removed the obsolete trait methods `decision_item_demand` / `inverse_item_demand` from retained-store `dispatch.rs`, retained-calculation `resident.rs`, retained-relationship `relationship-preparation.rs`; the relationship decision no longer checks `grant.maximum_items` against a private item quote (`retained_clone_grant_admits` already requires `maximum_items>0`; one item per step); retained-calculation `semantic-copies.rs` item quote of `RetainedFieldPreparation` now `usize::from(advance_work_demand(..)!=0)` (that framework type lost `advance_item_demand`).
- Missing `calculation/cursor.rs` handcrafted (never in git, not in the content store, not on disk anywhere): `XlsxCalculationIndex` (sheet-per-step lookup build), `XlsxCalculationStep`, `XlsxCalculationCursor` (scalar mode: skip array members and trusted unchanged caches, recompute, update on cache diff, clear + incomplete on unresolved/unsupported; array mode: per affected group `evaluate_with_calc`). API taken from the three call sites and the laws in `calculation/🧪️tests/🔬️unit`.

## Verified by
- `repo cargo ... check --keep-going -p xlsx-base-calculation -p xlsx-base-retained-calculation -p xlsx-base-retained-relationship` rc=0 (retained-store green in the run before).
- `test -p semio-s-artifact-stdio-xlsx-base-calculation` rc=101: the test target does not compile because the fixture `🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️streaming-ranges.json` (include_str at unit/🦀️.rs:156) is missing too (never committed). So the handcrafted cursor is compile-verified only; its laws were NOT run.

## Still missing (never committed anywhere; not recoverable; blocks the rest of the xlsx closure)
- `✏️editor/🔢️numeric/range-expression.rs` and `🧪️tests/🔬️range/🦀️.rs` (`RangeExpression`, `RangeExpressionStatus::Complete`, `coordinate(index)`): numeric crate does not compile.
- `✏️editor/🎮️commands/range-expression-work.rs` (`RangeExpressionWork::status(read,generation,revision,owner,preview,cx)`).
- `✏️editor/🧮️reference-work/`: anchor-revision, snapshot-alias, stable-preview, range-destination, ordered-numeric-rows, cell-owned-revision, cache-address.
- fixture `formula-recalculation/📊️streaming-ranges.json`
- `🧬️mutations/🔢️set-numeric-cells/` (+ tests), `🧭️canonical-edit/numeric-batch.rs`, `✏️editor` `number-format` (`../🧬️schema/💡️inferences/🔢️number-format/🦀️.rs`), mounted-store test modules `clipboard`, `formula_paste`, `sumproduct`, workbook-source `🧪️tests/🔬️discovery`.
- These are whole features (resumable range-expression pipeline, numeric set mutation, number formatting) whose API is only visible from call sites; reconstructing them blind would be inventing a feature, not restoring one. They need the author machine (likely a retired worker) or a spec.

## Verdict per blocked crate
All xlsx dependents stay blocked (numeric does not build, so commands, reference-work, editor, playground, playground-editor, vcs, vcs-editor-unit-tests, vcs-schema, vcs-tests): not re-checked, would fail on the missing files above.
Other blocked crates (flow-flow family, gis, equation, sequence, csv, docx oracle, procedural, brep, wfc-engine-job, fem) not touched in this lane.

closable:
- (none)
