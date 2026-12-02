# Time-travel scaling laws (tests-07-2)

Package `semio-plugin-tests-07-2 --lib`, laws in `time-travel-part-1/acceptance-blocked-review-and-long-history`.

## Finding 1: finalize turns (fixed)

Baseline run `time-travel-base.log`: 36 laws, 3 red. The finalize publication itself is cheap (about 340 driver turns at 100 operations). The 28 turns per operation (3237 vs 28888) are spent *before* the finalize starts: `has_pending_work` is true while `finalizeActive=false`, 2875 of 3237 turns at 100 operations, 27175 of 28888 at 1000.

Cause: `drive_time_travel_turn` ran exactly one cleanup unit per driver turn. `CloseOriginalSources` (retires the finished Report replay into the cleanup queue) answered `return` after one unit, and `time_travel_retire_step_context` (drains that queue) did the same. The Report replay of one operation holds about 27 cleanup units, so cleanup cost 27 turns per operation. The replay and the finalize publication already batch units in one turn; the cleanup drive was the one path that did not. It is constant work per operation (not O(history) per operation), but with a constant 7x over the law.

Fix (`time-travel/instance/turn-driving-and-replay-steps`): both drives loop up to `TIME_TRAVEL_UNIT_BATCH` (64) units per turn inside the turn's grant, summing the receipts (`grant_left` subtracts what the turn already spent), stopping on `should_yield`, an exhausted grant, or a unit that made no progress. Run `fix1`: `the_finalize_takes_a_constant_number_of_driver_turns_per_operation` passes.

## Finding 2: `the_authoring_replay_copies_bounded_bytes_per_operation` (open, not a regression)

Undo of a finalize copies 15.7 MB at 100 and 132 MB at 1000 operations: a constant 129 KB per operation, not O(history) per operation (100 ops: 157 KB/op, 1000 ops: 132 KB/op). Per-phase split of the 1000-op undo (turn tally, run `fix2`): authoring replay about 82 KB/op (about 170 one-item units of about 0.5 KB plus a 22 KB producer birth quote per operation), publication metadata digests (phase 4) about 23 KB/op, pending-report build (phase 6) and replay stage (phase 9) about 11 KB/op each, the close about 2 KB/op. The same magnitude was measured on 2026-11-26 (`GET-PROCESS-WORKING-END-TO-END/authoring-replay-retention.md`: 110 KB + 51 KB per op); the law was added red on 2026-11-27 (commit fa8a184) as a target. The 4 KB/op bound needs about 30x less copy: one reused preparation producer per replay instead of a fresh 22 KB owner per operation, and far fewer hand-off units per mutation-apply stage. That is a redesign of the retained mutation-apply and replay-preparation accounting, not a driver-level fix.

## Finding 3: `the_undo_of_a_finalize_over_a_long_history_lands_through_the_driver` (open, follows from finding 2)

At 3000 operations the first finalize costs about 49 KB/op, the undo authoring about 82 KB/op and its publication about 49 KB/op, more than the fixture caller's 528 MiB copy stock (`copied_bytes` 628 MB at the stall). The undo then sits in the authoring state (publication admission unfunded, `publisher=None`) for 600k turns until the 30 s pump deadline. An observer that refuses typed after 256 unfunded authoring turns (tried in `commit_report` and `ready` paths) never fired because those turns still spend work units, so it was reverted. Law 3 turns green when finding 2 is solved, or when the fixture stock is raised in proportion to the history (which only hides finding 2).

## Results

- Baseline (`time-travel-base`): 36 laws, 33 pass, 3 fail.
- With the cleanup batching (`time-travel-fix1.log`, plus an identical-behaviour rerun `time-travel-final.log`): 36 laws, 34 pass, 2 fail (laws 2 and 3). The finalize law passes; no other law regressed (`--no-fail-fast`, whole package).
- Temporary tallies used to find the causes were removed again (no `TTSCALE` left).

## Files changed

- `framework/products/os/modules/plugin/time-travel/instance/turn-driving-and-replay-steps/🦀️.rs` (`TIME_TRAVEL_UNIT_BATCH`, `grant_left`, batched `CloseOriginalSources` and retire loops)
- `framework/products/os/modules/plugin/tests/time-travel/🦀️.rs` (`pump_until` panic names the history diagnostic, progress and grant)

## Replay copy redesign

Status: not solved. Both laws stay red; no production code changed in this pass (the temporary unit histogram in `step_derived_report_replay_batched` is removed again; `time-travel-law.sh` is a new runner taking a log tag and a test filter).

### Measured unit histogram (undo of a finalize, run `d3`, 1000 operations, per operation)

Sizes of the retained owners (`size_of`): `ArtifactDerivedOperation` 10288, `EditReplay` 6544, `Edit` 392, `ArtifactReplayPreparationTask` 120, `...Retirement` 40, snapshot 56, mutation 32. The test snapshot is tiny, so the quotes are not driven by the document: they are the struct-size quotes (`RetirementDemand.copy_bytes`) that every one-item hand-off of the semantic preparation producer charges.

The authoring replay (`step_derived_report_replay_batched`, one `step_original_report_replay` unit per entry) charges roughly 75 distinct units per operation, always the same ones, totalling about 82 KB:

- producer birth (`prep=1`, first unit): 15688 B; two close/retirement units of the prepared producer (`prd=1 ret=1`): 9056 B and 8656 B; one more 3960 B; the remaining stage units are 3648, 3440, 2416, 2208, 2064 (2 x 1032), 2000, 1984, 1825, 1464, 1440, 1424, 1408 (x3), 1160, 1040, 888, 832, 640, 528 (history input advance), 496, 449, 440, 424 (x3), 369, 368, 360, 288, 280, 240, 152 (x3), 128 (x2) and 48 B units, plus 15 message-settlement units of 16 B.
- the other pieces measured in the earlier backtrace tally (run `d1`): publication metadata digests 39 posts x 592 B per operation (23 KB), the pending-report and replay-stage constructions of the completed-Report publication about 2.3 posts x 2.9 KB each (11 KB each), the publisher close about 2 KB.

### Why this cannot be fixed by one local change

The law needs the whole undo (authoring, metadata digests, pending report, replay stage, close) to charge at most 4096 B per extra operation, a 32x cut from 129 KB. Every one of the roughly 75 authoring units and about 40 digest units quotes a struct size of a producer sub-owner (`NativeSemanticPreparation` stages, `MutationApplyEdit` stages, post custody, captured snapshot source, history source, replacement/target capture), so no single site dominates: removing the 15688 B birth and the two roughly 9 KB retirement quotes (about 33 KB, "one producer per replay") still leaves about 49 KB in the authoring alone plus the 70 KB of the publication phases. A change that makes the per-operation copy constant by design has to remove the struct-size quotes from the per-operation path altogether, in four places at once:

1. Producer reuse: keep one `Box<dyn ArtifactReplayPreparation>` per replay and re-arm it for the next operation (`rearm(request)` on `NativeSemanticPreparation`), so birth and the final retirement of the producer shell are paid once per replay; the inner transient owners (projection cursor, edit, post custody, source authority) still close per operation and need their own quotes shrunk (borrowed or boxed state, not inline `NativeReceivingEffect`/`Option<...>` frames).
2. Identity digests: `OriginalReplayMetadata` hashes the edit id through `OriginalIdDigest` and compares ids in `OriginalIdentityCompare` one byte per one-item unit; an id window per unit (like the 64 B field copy of the private metadata issuer) cuts about 40 units to about 3 per operation, and the per-row phases 0..6 of `OriginalReplayMetadata::advance` should share one retained row view instead of re-quoting `NativeEditDigest` and `NativeEffectiveDigest` sized demands per row.
3. Completed-Report publication: `OriginalReplayPendingReport` and `OriginalReplayStage` are built per entry through `OriginalReplayResident::built` with `2 * size_of` quotes; they should be built once per publication and extended in place.
4. Hand-off units: merge adjacent zero-work stage hand-offs (`header::<Stage>()`) of the producer so one unit pays one real move.

Law 2 follows the same budget (about 180 KB/op over the first finalize, the undo authoring and its publication against 528 MiB for 3000 operations); it needs at least about 30% less per operation and therefore also depends on 1 to 3. It cannot be made green by the driver (no stock raise, no turn cap).

### Process notes

- A full cold build of `semio-plugin-tests-07-2` takes 29 to 45 minutes and every cargo run queued behind two other agents' long package runs for hours (the gate never opened for the 20 s poll interval, so the runner polls every 2 s); one diagnostic cycle cost 2 to 3 hours. The redesign needs about 4 more cycles per subsystem.
- The heap-observed close laws in `semio_framework_job` testing caller assert (capacity, release) equal the receipt, so a temporary diagnostic must be allocation free (fixed arrays, no `format!`/`BTreeMap`); an allocating tally failed the assertion once (run `d2`).
