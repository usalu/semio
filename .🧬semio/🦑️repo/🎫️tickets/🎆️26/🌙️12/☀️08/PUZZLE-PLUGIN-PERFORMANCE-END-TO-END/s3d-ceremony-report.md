# s3d-ceremony report

## Result
The ceiling is NOT reached. Mutation-latency law, before and after: translate ladder 9, delete ladder 9 (ceiling 8), on 1 and 180 objects. The per-turn census is identical (store units 134, turns 18-23 with 12/1/7/54/28/32 store units), so the merges below do not fire on the law's path, or do not change the unit count there.

## What the ceremony really costs (measured, seal level, fixture case 0, wide window)
Turns without a live tree: 25 = CountStart 1, Header 1, HashStart 1, **TakeOwner 21**, SourceClose 1, Finalize 1.
TakeOwner is not O(1): it hands the edit's owned fields back one field per item (work 1, 16 to 1168 copy bytes each), so about 21 one-item steps for a small edit. That is where most of the "22 steps per digest" go, not Header/SourceClose/Finalize. Each of those steps is real clone progress (copied_items 1), so chaining them inside one call cannot lower the item count; only a different hand-back granularity (several fields per item) could.

## Change kept (seal)
`🧰️framework/🔨️modules/📡️replication/🚪️io/📝️text/🧵️canonical/🔏️seal/🦀️.rs`:
- the phase match of `advance_within` moved into `phase_turn`;
- new `merge_next_phase`: on a wide window (>256) the O(1) step after a finished phase runs in the same turn and reports one item: Count tree end then Header, Hash tree end then first TakeOwner, SourceClose-empty then Finalize. Grant, depth and work quote are checked for the second step; a narrow window behaves exactly as before.
- `next_work_demand_within` quotes 256 more work when the tree has just terminated, so the merged step is funded.
Turns without a live tree for the pinned fixture: 25 down to 23 (two merges fire; the TakeOwner merge does not).

## Test pinned
`🧰️framework/🔨️modules/📡️replication/🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs`: `the_seal_ceremony_around_its_tree_passes_takes_a_bounded_number_of_turns` (at most 23 ceremony turns, digest equals the Node fixture digest). It failed at 25 before the change (checked with limit 0 and a 22 limit run: took 25 / 23).
Seal and edit-crate lib tests: 12 passed, 1 failed, the failure being the pre-existing `a_wide_window_seal_chains_fill_and_hash_to_the_narrow_digest_in_fewer_turns` (already reported by s3d-digest).

## Store bundle tests
`artifact_command_retirement` (kernel crate): 2 failures, neither from this change: `original_command_all_variants_retire_whole_physical_custody` ("command exact constructor refused") and `group_digest ... wrapper_retains_native_edit` which stalls at the admission stage of the digest wrapper (witness: only `admission` live, work quote 1, copy demand 8, depth 2), before the seal is reached. The wrapper and bundle were not edited.

## Why the law did not move, and what would
- Item-bound turns: turn 21 uses 64 units (54 store + 10 page). Merging bookkeeping steps saves a handful of items per digest; the rest of the 134 are real field hand-backs and fold/close steps.
- The three early Store turns (12, 1, 7 units) are far below the item grant, so they are limited by something other than items; understanding that is the likelier path to one turn (see the PreflightingCommit gate in `store/engine/bundle`, `blocked_here`, and the receiving headroom check).
- Candidate real fixes, not done: (1) hand back several edit fields per TakeOwner item (change in `RetainedCloneSource::take_authority_into`, `value/retained-clone/source`); (2) make the receiving run's minimum-headroom check admit chained small steps with the 8 leftover items; (3) birth the digest frame with its admission built (saves the first wrapper step, `digest/🦀️.rs`; not done to keep the exact-grant wrapper test intact).

## Logs
Under `T/🗑️generated/s3d-ceremony/` (law1.log, s*.log, g*.log, t*.log). No debug tracing remains in framework files.
