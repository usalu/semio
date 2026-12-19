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

### Test results (native cargo, `fleet-opt-check` target, load about 85)
- Daemon crate: `the_drain_policy_vectors_hold_for_the_daemon`, `the_follow_slice_grows_with_the_backlog_and_returns_when_it_is_small`, the pace tests pass; `bun test` of `🏃️daemon/🧪️tests/pace.test.ts` (every `pace("...")` key exists) passes.
- Engine crate, `--test scenarios`: the new `a_missing_pack_stays_in_front_of_the_loose_objects_across_turns_and_a_draining_replica_finishes_it_in_one_turn`, the two new vectors of `the_waiting_pack_order_vector_holds_for_the_rust_engine_only` and `the_apply_class_of_every_vector_and_a_bounded_follow_takes_source_before_refs_and_notes` pass; the partial-copy, chunk and verify tests (`a_present_file_of_the_right_length_is_verified_in_slices...`) are unchanged and pass in the full run (161 ok).
- Failing in the full engine run, none touches packs, lanes or the daemon: `the_content_compare_of_a_resync_is_...` (known), `a_staged_batch_checks_its_blobs_inside_the_workers_...` (another agent removed the `blob.is_file()` check from `stage_ahead` in the same file, visible in `git diff HEAD`), `a_register_far_behind_the_fleet_head_...`, `a_lifted_retirement_resyncs_receive_only_...`, `a_receive_only_restart_holds_until_caught_up_...`, `a_cold_join_of_a_divergent_checkout_...` (receive-only/lost-bytes paths with concurrent edits of other agents in the tree; not bisected, since no git command may modify the tree). Worth re-running once the tree is quiet.

## Caveats
- Machines pick this up only when their daemons restart on the new code digest; the drain slice is 20 s of a loop turn, so turns of a draining replica are about 20 s plus the duties; a restart still pays the 5 to 9 min state-load.
- The 8.7 GB pack is copied in 256 MB chunks (`chunkBytes`), about 34 turns with the in-turn continuation of a draining replica; the network volume latency still bounds the copy.

### Correction after the last full run
Final `--test scenarios` run: 165 passed, 7 failed, 11 ignored (the earlier "161 ok" came from an incomplete run). The seventh failure is `three_paths_that_never_apply_do_not_hold_a_retired_then_lifted_origin_back_from_its_resync`. Only the known compare test and the `stage_ahead` blob-check test have an identified cause outside this change. The other five (receive-only/resync/lost paths) were not bisected and not run without this change, so independence from it is unproven; re-run them on a quiet tree and suspect the pack pinning or `draining` flag first if they still fail.
