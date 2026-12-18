# Receive-only and far-behind replicas drain their queue first (2026-12-18)

Follow-up of `idle-rebaseline-replicas.md` and `replica-git-backlog.md`: m06 applied about 20 paths/min of a 106 000-path queue because the apply got 4 s of a 5 to 100 s loop turn and the 8.7 GB witness pack was ranked behind every loose object.

## Changes
All numbers are declared in `🏃️daemon/🧬️schema/🔣️.json` (Pace); the policy functions are pure and covered by vectors.

1. Drain mode (`🏃️daemon/🦀️.rs`, `drains`): a replica drains while it is receive-only with paths to apply or a compare running, or while at least `catchUpQueue` (2000) paths wait. While draining:
   - the apply slice is `drainFollowSliceMilliseconds` (20 000; was 4 000 for a big queue, 500 otherwise);
   - publish (touched flush, hot set, walk) is skipped while `receive_only` and (paths wait or the compare is open) (`publish_skipped`): such a publish can only answer `retry`; once the queue is empty and the compare done it runs again and lifts the rebaseline marker as before;
   - the watch group (hints, watcher, sweep/files/recent) and the git duties (`publish`, `apply`, `watch`) run once per `drainDutyMilliseconds` (30 000) (`duty_due`);
   - the stage pool is raised to `drainStageWorkers` (32; engine default 16), so loose-object blobs of the batch are copied in parallel (`stage_ahead` already stages ahead in parallel, only the width is new);
   - never skipped: heartbeat turn, store probe, health, status, attestation (own duty bound), supervision, persist, stall watchdog.
2. Apply order (`🛬️engine-follow/🦀️.rs`, `select_behind`): a pack file that is still missing ranks in lane 4, loose `.git/objects/` objects in lane 5, so working tree (1 to 2), refs (3), then packs and `.idx`, then loose objects. The pure order of `apply-class.json` (TS twin, checkout classes) is unchanged. A pack that is partially copied (`copying`/`verifying`) is pinned to the front of the next plan (before, the cursor moved past it and it was retried only when the pass wrapped, after all loose objects); a draining replica (`Replica.draining`) keeps copying it within the same turn. Once the pack is whole, `absorb_queued_loose` settles the loose objects it witnesses without a fetch.
3. Blob fetch parallelism: only the declared width (item 1). Per-path `put` of a loose object stays sequential because the rows apply in plan order.

## Files
- `🏃️daemon/🦀️.rs`, `🏃️daemon/🧬️schema/🔣️.json` (drainFollowSliceMilliseconds, drainDutyMilliseconds, drainStageWorkers)
- `⚙️engine/🦀️.rs` (`Replica.draining`), `⚙️engine/🛬️follow/🦀️.rs` (pinning, in-turn pack continuation; `purge_private_queue` made `pub` because the scenarios test of another change calls it from another crate)
- `🛬️engine-follow/🦀️.rs` (lanes)
- Tests: `🏃️daemon/🧪️tests/drain-policy.json` + `the_drain_policy_vectors_hold_for_the_daemon`; `⚙️engine/🧪️tests/🧫️fixtures/🕰️waiting-pack.json` (two new cases, text updated EN/DE) and `a_missing_pack_stays_in_front_of_the_loose_objects_across_turns_and_a_draining_replica_finishes_it_in_one_turn`.

## Results
See the end of this file.
