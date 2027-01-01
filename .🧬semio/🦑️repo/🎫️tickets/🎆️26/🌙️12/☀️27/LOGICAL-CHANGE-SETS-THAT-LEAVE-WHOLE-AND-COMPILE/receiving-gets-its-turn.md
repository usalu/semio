# 📥️ Receiving gets its turn (item 11 of the third build)

Stage: `~/.local/share/semio/second-build-receiving-turn-stage/`. Bases: `second-build-check-15-folder`. Nothing was built or run.
R = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`. Line numbers below are those of check-15.

## What changes

- `R/🏃️daemon/🦀️.rs`: new `Outbox`. It holds at most ONE open `Round`. Publish window, hot set and walk hand their paths to it, in one loop over the three lanes. A turn gives sending `publishSliceMilliseconds` (2000, was read by nobody) in total, not per lane. Then receiving runs, with at least as long as sending took (`follow_budget`, unchanged).
- Only one round at a time, so two lanes never commit into one open change set. A lane whose turn has not come waits. A lane that becomes free in the same turn gets what is left of the slice, at least one file.
- The round goes back to the waiting paths when the replica stops working (store down, pause, retired), resumes after a gap, only receives, or a slice fails. It is then judged anew.
- A failed slice no longer skips receiving for that turn. The error is still reported, at the end of the step.
- A stop or restart first sends the rest of the open round in one go (today a stop also waits for the running pass). Then the restart flush runs as before.
- `R/🔄️engine-refresh/📮️publish/🦀️.rs`:
  - the slice is measured on the clock of the settings (so tests can inject it);
  - vanished paths are looked at first, so deletions leave in the first slice (before: in the last one). The breaker still sees all of them at once;
  - a blocked replica leaves the round whole instead of dropping it;
  - the journal index is not dropped between the slices of one round.
- Tests: `R/🏃️daemon/🧪️tests/🦀️.rs` with `📤️receiving-turn.json`, and one in `R/⚙️engine/🧪️tests/🦀️.rs`.

## Tests (all NOT RUN, not even compiled)

| test | says |
|---|---|
| `an_arriving_file_lands_after_the_first_slice_and_all_own_files_leave_once_in_order_and_whole` | 1,000 own, 1 arriving: there after turn 1, within 3 s of the injected clock; all 1,000 leave once, in path order; a peer only sees whole windows of 256 |
| `own_files_leave_while_many_arrive` | 1,300 arriving as new versions, 10 own: each leaves in its own turn; all 1,300 arrive |
| `a_path_changed_between_two_slices_is_judged_anew_and_leaves_once_with_its_new_content` | the old judgement sends nothing |
| `a_round_of_undecidable_paths_ends_and_leaves_them_waiting` | at most one look per path |
| `a_slice_ends_by_the_clock_of_the_settings_and_the_first_one_sends_the_deletions` (engine) | should fail on the base text by behaviour: its slice runs on the real clock and sends deletions last |

- The daemon tests fail on the base text only because `Outbox` does not exist. They play the turn (window, slice, `follow_slice`) themselves. They do not drive `turns`. So the lane loop, the hot and walk lanes, the pacing by `clock.flush`, give-back and stop have no test of their own. The existing daemon tests run through them.
- The cost per file is injected through `Replica.marker` ("publish-file", 25 ms). The first turn's follow budget is real time.
- No third-party library can confirm these outputs. The tests check against the journal and the files.
- No TypeScript twin: `🟦️.ts` has no rounds of sending. The schema already had the number.

## What must be watched

- **Least sure: a set stays whole.** The set stays open (`open-set.json`) between slices. Publishes from elsewhere in between (reasserted intents, authority) update the same record. A round given back leaves the set open until its paths are sent again, so peers hold those files that long. A path skipped without `retry` (first-start hold, conflict copy) can keep `planned` non-empty. That was already so in any pass longer than one append batch (read).
- Sending is slower: about half the time when it competes with receiving, about a tenth while draining (2 s against 20 s). A big window therefore completes later for peers, because they apply it whole.
- Delete latency: a new deletion still waits for the open round to end (as it waited for the running pass today). In a walk round this can be long.
- Each slice repeats the preamble of `publish_pass` over all paths left: stat, `held_from_before` (hashes files on the first-start list), one index refresh. It is outside the slice clock, so it cannot shrink a slice to one file, but it adds to the turn.
- The history budget (10 s, 64 paths) and the pack budget are now per slice, not per batch.
- One commit (append plus `open-set.json`) at the end of every slice, about 10 store operations per 2 s.
- The 1,300 case: NEW arriving files above 10 % of a register of 1,000 rows or more stop all own sending ("register" ground, `publish_ground_verdict`) until they are applied. That is existing protection, unchanged. The test uses new versions of known files.
- `fleet.restarting()` alone does not run the restart flush (only `supervision.restarting()`). Already so; not changed.

## Single steps that can take longer than the slice (not rebuilt)

| step | upper limit |
|---|---|
| `judge_round`: `burst_members` hashes every known, applied file of the batch (walk: 2,000) | none |
| `blobs_within` (git) | `replayTimeoutMilliseconds` 10 s per slice, at most 64 paths |
| `read_tip`: tip, then the commits between | 10 s each, once per slice |
| `ask_history` | 2 s wait, the rest runs beside the loop |
| hash and store of one big file; re-reading an existing blob to prove it intact | none (file size, store speed) |
| any file call on a hanging store | none in the code (the mount's own) |
| merge of one text | files up to `mergeBytes` 8 MiB |
| `walk_step`, git phase, attestation round | not changed here |

## Reading question 1: what does one path cost in store operations (new source, by reading, not measured)

| case | operations below `settings.store` |
|---|---|
| unchanged | 0 |
| own new text | about 8: `held_by_others` stat (662, 669); `store_blob` (1143): stat of the blob, create + write + fsync in `tmp`, second stat, re-open of the staged file for the key check, rename. A first use of a folder adds a few |
| same, per slice or batch | about 10 for the commit (1160, 1199), plus one index refresh: list origins, list each segments folder, stat each segment |
| text waiting for git, question already open | 0 (`history_turn.waits`, before hashing) |
| text waiting for git, undecided | 1 folder listing per path per round (`history_readable` 859, 881); over a deleted head also `journal_readable` 822; rows of its journal read once (one open per event of that path) |

The guess "0.5 to 1.5 s per file" fits about 8 to 20 slow round trips. It is not proven.

**Does anything still read all journals, or ask the store once per waiting path, every round?**

- All journals every round: only if the index is over `journalIndexBytes` (200 MB). `keep_journal` (91-96) then drops it, and `judge_round` (295) and the pass each read every journal again. With this stage the slices of one round reuse it; before that change they would have re-read every 2 s.
- Once, not every round: after a start, and when a segment shrank, vanished or was rewritten (`📜️engine-history` 80), or a kept place is wrong (153, 168).
- A second index (`event_knows`, engine 703) has no size limit. It is kept, not re-read.
- `stored_shas` and `stored_put_paths` have no caller.
- Once per waiting path, every round: **yes**. The folder listings above (238, 822, 859, 881). In follow, a path whose blob is missing costs 2 to 3 stats per pass (`🛬️engine-follow/🧳️sets` 30, `🛬️engine-follow` 508, `🔄️engine-refresh/🛬️follow` 134).

## Reading question 2: 432 s in "fleet" on g1-m21 (still open)

- The lap holds the attest block of `turns` (daemon 673): `sync_complete`, then `Fleet::tick` (`🛡️fleet` 206-220).
- Read: none of it waits for the store. Attestation and `heads.json` are written on other threads. The shared locks are held only to copy.
- On the loop thread is only work in memory and one small local file: `digest.of` with `missing_shared_rows`, `manifest_rows`, `heads_summary`, `manifest_judgement`, `queue_blobs`, `unappliable_report`. All are linear in rows or queue. That explains seconds, not 432 s.
- Assumed, not checked: the process did not run (paging, memory pressure, priority), or the lap clock counted a sleep (`Instant` does on Windows, not on macOS). A slow-turn line with memory and CPU time of that turn would decide it.

## Not run

Build, compile, every test, rustfmt, clippy. No measurement. Nothing on live, no other stage, no git command that changes anything.
