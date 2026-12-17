# anak27: world_relocate_on_nakagin publication-stalled

## Root cause
The stall is not in the store bundle. `advance_apply_batch_inner` (store/engine/bundle) is healthy: item 129 hands over to item 130's preparation, whose Project phase (paged-one-item `Phase::Project`, native projection/replay) runs a resumable cursor over a very large item for tens of thousands of turns (30645 Project turns for this op). Each such turn pays funded work units and moves the projection frontier inside the item, but copies nothing and leaves the item checkpoint unchanged, so the store answers `PreparationProgress(checkpoint, default)`.

The stall witness (`MountedTypedCommandFullOperation::note_publication_progress`, retained-command/full-operation) counted progress only as "checkpoint changed OR ownership receipt != default". Work-paying turns were therefore indistinguishable from a spin; after `TYPED_OPERATION_STALL_FAULT_CEILING` (4096) consecutive such units the healthy operation was faulted with `interactive-job.publication-stalled` (setActiveExample). This matches the probe (checkpoint frozen at cursor 129, >36000 default-ownership units). Same class as the earlier capsule-dream 5745-mutation fix, one level deeper (inside a single item).

## Fix (bounded work always counts as progress; no budgets raised)
- `retained-command/full-operation/🦀️.rs`: new pure `publication_frontier_moved(checkpoint_changed, ownership, work)` (moved when checkpoint changed, receipt non-default, or funded work paid); `note_publication_progress` takes `work` and uses it.
- `instance/typed-operations/staging/publication/typed-operation-unit/🦀️.rs`: passes the unit's paid `work` on the `PreparationProgress` arm (0 on the other arms).
A true no-op unit (no checkpoint change, no receipt, no work) is still a stall.

## Regression test
- `retained-command/🧪️tests/🔬️unit/🦀️.rs`: `a_work_paying_projection_turn_that_copies_nothing_is_publication_progress`, JSON fixture driven by `retained-command/🧪️tests/🧫️fixtures/🧮️publication-frontier.json` (5 cases incl. the stalling one; the work-only case fails before the fix).
- Probes: none added, nothing to remove.

## Results
Not yet verified: the queued runs sit in the capacity scheduler ("Queued at position 1", behind another promotion) for over 90 minutes. Script `anak27-chain.sh` is still running in the background and writes `🗑️generated/anak27-1.log` (unit test `a_work_paying_projection_turn`) then `anak27-2.log` (editor-budgets world_relocate_on_nakagin); poll for the line starting `exit `.
Caveat: the diagnosis (work>0 on the stalled turns) is inferred from code, since the earlier probe logs are gone; if anak27-2 still stalls, the stalled turns pay no work and the cause is a genuine no-op in Project/projection.
