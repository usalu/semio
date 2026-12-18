# Idle rebaselining replicas g1-m17 and g1-m06 (2026-12-18)

## Verdict
The root cause is not proven. The replicas were not deadlocked: after `restart-replica` both drain, but slowly, and the code gives no single hang to fix. What is established:

1. The store of the workers is a network volume (`/Volumes/semio-store`, the m17 log has `store-unreachable` / `store-reachable` at 04:59). Every blob read, journal read and existence check of an apply is a network round trip to the loaded coordinator (load ~80). This bounds the apply to roughly 1 to 3 paths per second per worker, while a healthy worker with a tiny queue never notices.
2. The apply gets one slice per loop turn (`catchUpFollowSliceMilliseconds` = 4000) but a loop turn on these two machines lasts 5 to 100 s: `publish` costs 2 to 18 s per turn on m06/m17 (20 ms on healthy g1-m10), `watch` 0.3 to 2 s, `git` up to 25 s, `fleet` 0.6 to 4 s. The apply duty is therefore about 10 to 25 %. Log evidence (m17, 04:56 to 04:59 UTC): 1 to 14 "Applied N change(s)" per 5 to 30 s turn.
3. Restart cost: `state-load` took 5 min (m06) and about 9 min (m17) before the first turn (checkpoint 256 to 270 MB, state-load stage of the activity file).
4. The queue is mostly loose git objects (class 3, ranked after all fresh working-tree traffic) that no witness pack holds: `absorb` shows examined == left, settled 0 on both. The 8.7 GB pack `pack-c813ea23...` (blob 75ea1b40, 8 726 909 675 bytes, put by g1-m01 at 1797187741248) is the pack that would witness them; it is applied in 256 MB chunks (`chunkBytes`) and is a `waiting_pack` ranked last. No machine disk growth was seen (m06 -110 MB, m17 +70 MB in 20 min), so the pack is not being staged on either machine.
5. The reported progress was misleading: while `rebaseline.json` exists, `activity.json` `done/total` is the compare progress (`checked/total`). Once all rows were compared (`CompareState.rows`) and only the sweep waits for the queue to drain, that counter never moves again (m17 442135/443335, m06 434687/441958, identical before and after the restart because it is checkpointed in `compare.json`). The drain of the queue was not visible at all, so "no progress for 90 min" was partly an artefact; `progressMs` stood still. `Replica::work_done` documents itself as the progress figure but nothing calls it.

## Observed state after restart-replica (05:2x to 05:45 CET)
| | queue.incoming | absorb examined/left/settled | turn | note |
|---|---|---|---|---|
| g1-m17 05:24 (before) | 13 416 | 12 582 / 12 581 / 0 | refresh-read | no progress ~90 min |
| g1-m17 05:34 | 13 452 | 64 / 64 / 0 | apply 153 s follow | first turn after 9 min state-load |
| g1-m17 05:42 | 13 186 | 4 800 / 4 800 / 0 | 5 to 25 s | draining ~65 to 110 paths/min |
| g1-m17 05:44 | 13 159 | 5 504 / 5 504 / 0 | 21 s | |
| g1-m06 05:24 (before) | 106 686 | 103 188 / 97 532 / 5 655 | apply | no progress ~94 min |
| g1-m06 05:45 | 105 817 | 7 616 / 7 616 / 0 | 8 s | draining ~20 paths/min, i.e. hours to days |

`sync` stays false in both attestations (queue not empty). The beat steps sampled were `apply` (about 75 %) and `refresh-read` (about 25 %, the marker that `rebaseline_caught_up` leaves behind in `compare_step`/`repair_register_gap`).

## Hypotheses tested and ruled out
- Livelock of the single-slot partial copy (`partial::advance` forgets other partials): only one live put is above 256 MB (the 8.7 GB pack; the other giants 8.5 GB, 1.4 GB, 857 MB are no head), so no alternation.
- `reapply_kept_rows`, `compare_step`, `absorb_queued_loose`, `gate_sets`, `stage_ahead`, `put` for stale trees, `publish_paths` of applied paths: a synthetic replica (440 000 register rows, 12 000 blob-missing loose objects, 3 000 stale-tree puts, receive-only marker) keeps every turn at its 4 s slice and applies 400 to 500 paths per turn locally. No unbounded step exists in the engine; the cost is the network store and the loop duties.
- `retired-read`/`refresh-read` waiting on a condition that cannot occur: the retirement lift was read (`retired.json` retired:false, probation); `refresh-read` is only a stale step marker.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs`: new `Replica::compare_rows_done`.
- `.../🔁️replica/🏃️daemon/🦀️.rs`: the progress of the turn is the compare counter only while rows are still being compared; once `compare_rows_done` it is `peak - left` (drain of the queue), so `done`/`progressMs` move while the apply works.
- `.../🔁️replica/⚙️engine/🧪️tests/🦀️.rs`: `the_compare_reports_its_rows_as_done_once_only_the_sweep_waits_for_the_queue`.

## Tests
- `cargo test -p semio-framework-replica-engine --locked the_compare` passes (new test).
- `cargo check -p semio-framework-replica-daemon --locked` passes.
- `the_content_compare_of_a_resync_is_bounded_resumable_after_a_restart_and_ends_the_marker_only_when_done` fails at `assert!(b.compare_done())`; it exercises code this change does not touch (compare_step, sweep_step) and the tree holds concurrent uncommitted edits of other agents (`stage_ahead` blob checks, `checkout`); not investigated further.
- No JSON vector/oracle added: the change is a daemon progress choice without a TypeScript twin (`work_done` has none either).

## Recommended next steps (not done)
1. Give a receive-only catch-up replica (`receive_only`, empty journal, queue above `catchUpQueue`) a much longer follow slice or repeated slices per loop turn, and skip `publish`/`watch`/`git`/`fleet` laps that cannot have work (a replica that publishes nothing spends 2 to 18 s per turn there).
2. Make `state-load` of a 256 MB checkpoint cheaper (5 to 9 min dead time per restart).
3. Apply the 8.7 GB witness pack before the loose objects of the same repository (or absorb loose objects by pack names read from the store's copy of the idx) so `absorb` can settle 100 k objects without any fetch.
4. Take the blob existence and copy reads of the apply off the network volume latency by deeper parallel staging for the class-3 bulk (`stage_ahead` batch shrinks to 8 when a stage exceeds half a slice, which a slow store always does).
