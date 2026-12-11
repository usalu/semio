# 🔎️ Hydration fold batching - 2026-12-10

Status: implemented and natively tested; NOT yet exercised in a rebuilt component (coordinator rebuilds note/gis/stdio-text/stdio and re-probes). The live hydration quote path (`fold_step_quote`) compiles (`cargo check` of `semio-os-store-document`, `semio-plugin-window-config`) but its native Fold phase has no harness; the job and the receiving accounting are tested natively below.

## Cause of the 500 turns per edit

- Every receiving step quoted and ran ONE retained item. A step then did one coroutine poll or retired one waiting owner; a fold edit has about 40 awaits plus one retirement per dropped frame, so 12 edits took 7191 turns (one-item reference, body 4096).
- Raising only the item grant did nothing (3.4x at best): three structural limits stopped a larger step early.
  1. One allocation marker per receiving step: a second allocation in the same step failed with `typed frame allocator marker occupied` / `original page allocation attempt is occupied`. Only `retire` summed the marker.
  2. The step did one phase only: a poll batch ended when a frame dropped, then one retirement, then the step ended; polls and retirements never chained.
  3. The quote of a later await's demand is unknown until it is polled, so a batch quoted capacity 0 and stalled the coroutine at its next page or frame.

## Change

Replication crate `🔁️fold/` (`semio-framework-replication-history`):
- `summed_marker` in `charged`, `charged_local`, `charged_split`: every primitive runs with an empty marker and its fresh allocation is added to what the step already recorded. One step may allocate many times and the receipt still equals the heap (asserted natively with `observe_backing`).
- `step_granted_result` chains `step_action` (the old single action) while the grant has items, the lent effect has work (`work_left`, one page for polls, the owner's `next_computational_work` for retirements) and progress is real. `cleanup` retires every waiting owner in one step; the poll loop stops after two polls that admit nothing and complete no pulse (`stalled`), so a blocked coroutine does not burn the grant.
- `batched_step_grant(items, body)`: copy/capacity/release scale by `items` with the schema-declared per-item floors; `items <= 1` is exactly the old `next_step_grant(1, body)` (the reference path). Depth is the per-action ceiling.
- `step_original(native, body, items)`, `original_step_demand(body, items)`, `original_batched_step_work(items)` (one full step plus one body page per further item), `ORIGINAL_MAXIMUM_BATCH_ITEMS`. `authored` (cold turns) scales its work with the item grant.
- Schema-declared budgets: `🔁️fold/📦️batch/batch.json` (+ schema + bun test): `maximumItems 1024`, `itemCopyBytes 4096`, `itemCapacityBytes 4096`, `itemReleaseBytes 1024`; the Rust constants are asserted equal to it natively.
- `window config` and `store replay supersession` callers pass 1 item (unchanged behaviour).

Hydration `📥️fold/🦀️.rs`:
- `fold_step_quote` quotes the largest item count (halving from `min(maximumItems, remaining items - headroom)`, never below the items the step needs at once) that `turn_quote_verdict` funds against BOTH the remaining step grant and the issued turn ceiling, with work scaled by `original_batched_step_work`. So the quote scales with the measured Source stock and the turn ceiling and is bounded by the declared maximum; nothing is quoted that the ceiling can never fund. Only when even one item is short does it wait (`last_wait` written) or fail typed (`Unfundable`).
- `fold_quote_verdict` takes `quoted_items`: `step_items > quoted_items` is `ItemsPerStep` (was `> 1`). Fixture rows `quotedItems` added (13 rows, python oracle `🐍️fold-quote-oracle.py`: 13 rows, 0 failed).
- Invariants kept: `with_native_receiving_exact` for birth and step, every pending retirement frame fits `quoted_items` (`original_step_items`), the output/rejection handoffs stay one item, every silent exit still writes `last_wait`.

## Measured (cold job, `batched_step_grant`, turns to finish; reference = 1 item)

| edits | 1 item | 64 | 256 | 1024 |
| --- | --- | --- | --- | --- |
| 0 | 312 | 12 | 7 | 7 |
| 1 | 972 | 68 | 28 | 10 |
| 3 | 2067 | 147 | 42 | 18 |
| 12 | 7191 | 482 | 143 | 37 |

Page size does not change the counts (4096, 64, 1 identical to within 1 turn). 12 edits: 7191 -> 37 turns at the declared maximum (190x); 64 items is already >= 14x everywhere.

## Tests (all PASS)

- `spr` `tests/original_quote_fold.rs` + `tests/fixtures/original-quote-fold.json` (logs 0/1/3/12 edits x bodies 4096/1000/64/8/1 x batch 64/256/1024): `an_exactly_quoted_fold_finishes_and_hands_over_its_output` (reference path) and `a_batched_fold_equals_the_one_item_fold_in_far_fewer_turns` (output Debug-identical to the one-item reference, turns x10 <= reference). Run: `T/cargo-env.sh .../📡️spr/📦️packages/🦀️rust test --locked --test original_quote_fold`.
- Replication `rejection_laws::batched_original_steps_account_every_allocation_and_equal_the_one_item_fold`: the NATIVE receiving path (`step_original(native, body, items)` under the physical and work recipients), counts 0/1/3/12/48 x items 64/256/1024: equal output, `allocated == retained_capacity` and `released == released_bytes` on every turn, >= 10x fewer turns from 12 items on. Also asserts `batch.json` equals the constants.
- Whole `semio-os-spr` suite (needs `SEMIO_TEST_ARTIFACT_DIR` for one io test) and the replication-history crate: PASS.
- Oracle: the one-item path is the reference implementation; no third-party library folds coroutines.

## Not done / risks

- Hydration Fold phase not driven natively (no StepContext harness); `💧️hydration/🧪️tests/🔬️unit` is still wired by no `[[test]]` (updated for `quotedItems`, unbuilt).
- The cold harness cannot show a larger grant than the Source holds; in the live ladder the first quote above the Source stock simply halves.
- After rebuild expect the probe `hydration[...]` line to show `step_items`/`last_wait` only on a real shortage.
