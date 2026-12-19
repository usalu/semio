# Replica daemon slow turns (g1-m06, g1-m21) and rebaseline that never lifts

## Evidence
- `slow-turn` (loop turns of 34-91 s) on g1-m06 (git=19-22 s, follow=11-18 s) and g1-m21 (follow=45-81 s); g1-m11 and g1-m14 are healthy (0.5-6 s). Not fleet-wide: it hits replicas that are receive-only with a rebaseline marker (`resync {rebaseline:true, resynced:false}` on m04, m05, m06, m21).
- g1-m06 log: "This binary is not a sealed one ... the daemon only receives", "Git cannot read this repository: tip-missing"; beat shows 445k rows queued, 444 409 done.

## Root cause
1. `drains()` and the `holding` gate of the loop counted `replica.queue.len()`. The queue always holds the rows of the virtual index realm (settled only by the git glue, "stay queued by design") and unappliable rows. So every receive-only replica was permanently "draining" (follow slice 20 s, `drainFollowSliceMilliseconds`) and permanently "holding" (publish skipped).
2. The lift of the rebaseline runs inside `publish_paths` (needs `open_queue()==0`, which already ignores those rows). With publish held forever the marker is never lifted: rebaseline never completes, kept/lost rows never converge (kept local edits stay unpublished and `sync_complete` stays false).
3. While draining, watch and git duties run every `drainDutyMilliseconds` (30 s) with no cost bound. The git phase (`publish`, `apply`, `watch`: several git processes over a ~90k-file index, plus fold/diff on failure) cost ~20 s each time, i.e. ~40 % of the loop, and ran again in the very next turn because a turn already exceeded 30 s.

## Fix (daemon crate `🔁️replica/🏃️daemon`)
- `drains` and `holding` use `open_queue()` (appliable, non-index rows) instead of `queue.len()`.
- New pure `git_gap(cost, dutyPercent, maximum)` and Clock field `git`: the git phase waits `cost*(100/gitDutyPercent-1)` ms after a run, at most `gitMaximumGapMilliseconds`. New pace keys `gitDutyPercent` 10 and `gitMaximumGapMilliseconds` 120000 in `🧬️schema/🔣️.json`. A 20 s phase now runs at most once per 120 s; a fast one is unchanged.
- Vectors `gitGaps` in `🧪️tests/drain-policy.json`, new test `queued_index_realm_rows_and_unappliable_rows_neither_drain_nor_hold_the_rebaseline_lift`.

## Not done / remains
- The follow phase of a genuinely draining replica still takes up to the 20 s slice (plus pre-steps; m21 overshoots to 45-80 s, probably refresh/absorb/rank steps on NFS before the apply gets its half-slice); not profiled because the native daemon has no sampler.
- Why m21's `package.json` holds old bytes (kept as an edit after the marker, 1535 lost rounds) is unverified; with the lift unblocked the compare should replace it, to be checked after the fleet runs the new binary.
- m06 `tip-missing` git breakage is a separate repair path.
- Fleet picks the change up when daemons restart on the new code digest.
