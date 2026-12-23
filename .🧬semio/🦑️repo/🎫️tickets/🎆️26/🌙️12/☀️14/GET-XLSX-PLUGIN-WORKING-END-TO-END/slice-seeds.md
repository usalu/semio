# 🎲️ Dependency-law seeds 38 and 47

Run one seed: `XLSX_SEED_FIRST=38 XLSX_SEED_COUNT=1 ./run-built.sh seed38 <overlay> 120 'xlsx-base/[0-9a-f]+/out/formula_mutation_laws-' recalculating_after_structural_edits_equals_calculating_the_whole_workbook_1_of_4 --nocapture`

## Seen with the 11:06 program
- 38: step 4 deletes row 5 of sheet Two; `Two!D2 = RAND()+D1` keeps the step-3 draw without `ca`, both runs.
- 47: step 1 deletes row 4 of sheet One; only the reference run marks `One!D6 = SUM(Sales[[#Headers],[b]],B2)`; value 0 on both. The header text is not rewritten (the table is on the other sheet).
- Temporary `[VOLATILE]` traces in `🧮️recalculation/🦀️.rs` and `🧾️settle/🦀️.rs` (only with `XLSX_SEED_FIRST`); remove after the fix.

## Causes
- 38 (and the RAND seeds): a result whose inputs have no stored result was dropped at authoring, but the emitted operation named only the gesture's changes, so a formula no change reaches (volatile) was never marked. `authored_results` now names every formula it does not carry among the changed areas.
- Regression of that fix (11:58 build, OFFSET/INDIRECT cleared at step 1 of many seeds): naming an area reaches every open formula, and `recalculate_now` had not confirmed them. Confirmation now reaches from the computed and unverified cells too.
- 47, 433, 495, 729: a calculation that evaluated an unchanged circle on demand gave its readers no value (marked), while the run through the index read the circle's stored results. `stored_on_circle` (`🧮️calculation/environment.rs`) gives readers the stored results of an unchanged circle. Fixture `🔁️circle-readers`.
- after_every_edit seed 36: law fault. A marked result over an unconfirmed input may stay old; the law now excuses exactly marked cells without an inputs revision.
- Open: a formula that is volatile and uncalculable is neither cleared nor marked (by design of `outdated_results_marking`).
