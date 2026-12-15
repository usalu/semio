# Replica stale overwrites on g1-m15 (Dec 13 04:58Z and Dec 14 08:31Z)

## Verdict, prominently

**g1-m15 is retired right now, so every edit of an existing path made on this machine is at risk.**

- `/Volumes/semio-store/v1/origins/g1-m15/retired.json`: `retired:true`, by g1-m14, hlc 1797237762267 (Dec 14 08:42:42Z). Reason: "probation: a put of ...project-farm/tests/warm-jobs/🟦️.ts differs from the head of its path".
- `retired.audit.jsonl`: this is the second cycle tonight.
  - Cycle 1: probation by g1-server 04:55:06Z, retired again 04:58:56Z by g1-m03 and g1-m12 (put of `warden/tests/nested-grants/🟦️.test.ts`).
  - Cycle 2: probation by g1-server 08:39:43Z (log "no longer retired" 08:39:59Z), retired again 08:42:42Z by g1-m14.
- `~/Library/Logs/semio-fleet-replica.log`: "This origin is retired: the daemon only receives and publishes new paths" at 08:42:42Z, and again on every restart from 02:32Z on.
- `origins/g1-m15/attest.json`: `sync:false`, `latency.samples.publish:0`, `queue.incoming:7` (blob-missing), `pending` code not yet admitted. Publish counters are not moving.
- While retired, only first puts of new paths publish (`publishNewPathsV1`). Modifications stay on this disk only.

## Why peer content won (answers to the hypotheses)

- (a) confirmed, in a different form from the one guessed.
  - The origin was not unsubscribed. It was retired by peers: on lift, the daemon publishes its whole backlog of edits in one burst (17 puts with `base` at 08:42:38 to 08:42:40Z). A put whose `base` is not the receiver's head is refused under probation, and the origin is re-retired within about 3 minutes.
  - Edits made here never reached peers. g1-m12 never saw our lineage, and last-writer-wins dropped one side.
  - The coordinator's correction fits this. g1-m12's versions of the 12 files contain other agents' new work (for example `requirePreparedComponentFactoryRostersV1`), so they are a diverging lineage from the same base, not an ancestor of ours. I checked `m12 lines subset of ours` and it is False for exactly those 12 files. The other ~48 g1-m12 puts of the same walk are byte-identical to our content.
- (b) confirmed, as a design flaw. g1-m12 published about 60 files in sequence at 08:30:52 to 08:30:59Z, 80 to 100 ms apart, which is a daemon walk after a restart. The hlc of an event is the **publish time**, not the time the content was written.
  - The apply (`olderCopyV1`, Rust `is_older_copy`) treated any local file whose mtime lay more than 120 s before the inbound hlc as "an older copy, never an edit". That wrongly includes local work written hours before, after our own apply.
  - Result: `lose=false, older=true`, the local file went to `.cache/f/lost/<hlc>-g1-m12/` and the peer content was installed. The Dec 13 04:58Z event had a second path: the lift resync (`rebaseline`) set back every edit older than the marker as "stale tree".
  - The same flaw exists on the sender side. After `keepNewer` the row carries the peer hlc with an unknown stamp, and the publish check `staleBaseVerdictV1(current.hlc, mtime)` would drop the kept edit as "stale" and apply the head over it.
- (c) not supported by the data. g1-m12's hlc timestamps lie within the apply latency (about 10 s) of the apply log lines here.
- Extra cause of the Dec 13 panic: `daemon pace resubscribeMilliseconds` is missing from the `Pace.const` in `daemon/🧬️schema/🔣️.json`. That is the schema fix mentioned in the task. I did not touch it or rebuild the daemon.

## Changes (schema-first, TS/Rust/Python twins in step)

1. Pure verdict `OlderCopyCase` (`🎣️tiers/🧬️schema/🔣️.json`, vectors in `🧪️tests/🧫️fixtures/🔣️.json` `olderCopies`, 10 rows).
   - Verdicts: `edit`, `older`, `ask`.
   - A file written **after the replica's own applied row** (mtime greater than the stamped row mtime) is never older by age alone. It is older only if the fleet published exactly its bytes before (`ask` leads to a blob lookup). Never-published bytes are new work, however late the peer published.
   - Implementations: `olderCopyVerdictV1` (`🎣️tiers/🟦️.ts`), `older_copy_verdict` (`🎣️tiers/🦀️.rs`), Python oracle `🎣️tiers/🧪️tests/🐍️.py`. Runners: `🧪️tests/🟦️.ts` and `🧪️tests/🦀️.rs` (`older_copies_follow_the_shared_vectors`).
2. Apply wiring.
   - TS: `olderCopyV1(..., known)` in `🔁️replica/🛬️materialise/🟦️.ts`.
   - Rust: `is_older_copy(..., applied_mtime_ms)` in `🛬️engine-follow/🦀️.rs` and its 2 call sites, including `⚙️engine/🦀️.rs`.
3. Publish-side consistency (so the second line of defence does not undo the first).
   - TS: `keepNewer` records the kept edit (`keptEditV1`). The publish stale check in `🔁️replica/🟦️.ts` skips a kept, unchanged edit.
   - Rust: `kept_edits` on the `Replica`, set in `keep_local`, checked at the stale check in `⚙️engine/🦀️.rs`.
4. A retired origin can no longer keep local edits silently.
   - TS: `publishNewPathsV1` collects modified existing paths and notes a bilingual `blocked` event, reason `retired-unpublished`, with count and first path (`retiredUnpublishedMessageV1`).
   - Rust: `publish_new_paths` fills `held_edits`. The daemon walk emits `daemon.retired-unpublished` (text added to `🏃️daemon/📖️texts/🔣️.json`).
5. End-to-end fixture `🔁️replica/🧪️tests/🧫️fixtures/🧓️older-copy.json`: two new cases with `appliedAgeSeconds`.
   - An edit written after the apply, which looks 400 s old against the entry hlc, is kept and published.
   - The same edit with bytes the fleet published before is still replaced.

## Tests

- `🎣️tiers/🧪️tests/🟦️.ts`: 328 pass (includes the 10 new vectors).
- `🧓️older-copy.ts`: 5 pass (TS twin of the new cases).
- `🚷️retired-puts.ts`: the new `retired-unpublished` assertions pass. The test then fails at `retire(false)` ("A lifted retirement needs a probation"). That is an existing failure, not mine: 3 of 5 tests in the file fail on the same `writeRetirementV1` call. The helper needs a `probation` object. Not fixed here.
- **Rust is NOT verified.** `test_rust` for the tiers vector test was refused: "Cargo runs only through the native repo binary" (a 343 s run). The Rust code (tiers, engine-follow, engine, daemon, the new engine test `a_retired_origin_names_the_edits_of_existing_paths_it_holds_back...`, the changed older-copy fixture test) has been written but never compiled. Compile and run it before the native daemon is rebuilt. Landing it triggers a daemon rebuild and handover; I did not trigger one.

## Not done, and why

- Sender-side probation gate. The probation put verdict (`probationPutVerdictV1`) exists on the receiver. The sender should hold a put whose `base` is not its own manifest head. I could not establish why `nested-grants` (base equals our own previous put) was judged "differs from head" by g1-m03/g1-m12; their held ledgers are not available here. I did not build a gate on a guess.
- Concurrent lineages that both reach the fleet are still last-writer-wins at the head. The local 3-way merge (`mergeLocal`) and the conflict ledger apply only when the local side survives. With change 2, the local side now survives and goes through the merge, or is kept and published on top.
- `held-stale.jsonl` is 259 MB with 592,000 rows and growing. It is not a cause of this incident, but it should be reviewed.
- The 12 files in `lost/*-g1-m12` were not touched. The coordinator is merging them by hand.

## Scratch

`🗑️generated/replica-stale/` holds `trace.py`, `cmp2.py` and `probation.py` and their output.

## Follow-up (coordinator steps 1 to 4, Dec 14 09:05Z)

### Overwrites by g1-server
- g1-server displaced three of my files with its own versions: `replica/🟦️.ts`, `daemon/🦀️.rs` and `engine/🧪️tests/🦀️.rs`. The displaced copies are `.cache/f/lost/1797237715033`, `…238302285` and `…238848361` (`-000000-g1-server`).
- I merged by hand against the current files and kept g1-server's changes:
  - The daemon `sync-paused` phase change is intact.
  - The held-stale ledger test change is intact.
  - My pieces re-applied: the `held_edits` emit in `daemon/🦀️.rs`, `appliedAgeSeconds` and `a_retired_origin_names...` in `engine/🧪️tests/🦀️.rs`.
- Re-verified at 09:05Z: my markers are present in all 21 edited files.
- Edits will keep being displaced while this origin is retired. Re-check before relying on them.

### Step 1: retired-puts test helper
- The helper now writes `probation:{untilMs:clock.now}` when it lifts (`🧪️tests/🚷️retired-puts.ts`, line 25).
- **Not verified.** `test_file` ran 4 times against a source snapshot of the file that is stale (`.lv/o/3f08/s/repo-2/…/🚷️retired-puts.ts`, 00:52, old line 25).
  - The snapshot sha stayed `629fffd7d227` after touch and after a rewrite. Other files took my edits.
  - It looks like a snapshot-capture defect on this retired machine (the live-tree change feed is not picking the file up). It is not a test defect.
  - The test needs a rerun once the snapshot catches up. Expect 5 of 5, since the only error was the missing probation.

### Step 2: Rust verification
- The refusal is a merge-mode artefact. `test_rust` with `no_merge:true` works, and the tiers crate compiles in about 6 s.
- `semio_framework_replica_tiers::tests::older_copies_follow_the_shared_vectors` passes, so the Rust vectors match the TS and Python vectors.
- The engine crate (`--test scenarios`) did **not** compile. The failures are in other agents' in-progress work, not mine: `engine-persist` imports `book::load::replay_previous` and `state::checkpoint::write_checkpoint_kept`, and neither exists in the current `book` and `state` crates.
  - My Rust changes in `engine-follow` and `engine` are therefore compile-unverified and execution-unverified. They are the `is_older_copy` signature, `kept_edits`, `held_edits` and `publish_new_paths`.
  - Run the two scenario tests once that other breakage is fixed.
- The engine was not rebuilt and the daemon was not handed over.

### Step 3: sender-side rebase after a lift: NOT implemented
I did not build it. The question of why the nested-grants put was judged "differs from head" is still unanswered, and a guard built on a guess would not be safe. What I established:
- **Facts for nested-grants:** put `c20de00f` was a first put (base null) at 03:19:12Z, made while retired and admitted as a `new-path` put. Put `b82b3b53` at 04:58:55Z had `base c20de00f`, our own previous put. g1-m03 and g1-m12 judged it "differs from the head".
- **Hypothesis (untested):** the receivers' head for that path was not `c20de00f`. The first put may have been held or refused there, so the head was something else, or none.
- **How to test it:** read the `.cache/f/held-stale.jsonl` and conflicts of g1-m03 or g1-m12. They are not readable from this machine.
- **Design if it holds:**
  1. A sender on probation takes the base from the **fleet manifest head**, never from its own last put.
  2. If the manifest head differs from the applied row and the path is not queued, it applies the head first. The apply goes through `mergeLocal` three-way or `keepNewer` and writes a conflict record.
  3. Only then does it publish on the head base. A path with an unapplied head (the 7 blob-missing paths here) is held, never published.
  4. The pure verdict `RebaseCase` (`publish` | `hold` | `rebase`) needs schema, TS, Rust and Python vectors, like `OlderCopyCase`.

### Step 4: can this machine be un-retired safely?
**No, not yet. I did not clear it.**
- `retired.json` is `retired:true`, by g1-m14 at 08:42:42Z, with no `autoLift`. Its reason says it stays until a person or the coordinator lifts it.
- **Why it is unsafe:**
  - `attest.json` now shows `sync:true`, apply samples 8 and publish samples 0. The origin is receiving normally.
  - But it still has local edits on stale bases, and the step-3 guard is not built. A lift would repeat the burst and a third re-retire within about 3 minutes.
  - The step-3 guard is the precondition for a safe lift.
- **Sanctioned command:** `retire g1-m15 --undo` through the replica command (`⌨️command/🟦️.ts`, `--worktree --store --reason`, optional `--stay` and `--force`). It writes a lift with a one-hour probation (`probation.untilMs`).
- **Who may run it:** any machine that writes a retirement record for another origin, in practice the coordinator or a person. I did not use it, because it would make every local edit publish on a stale base. That is exactly what got this origin re-retired.
- **Before lifting:** make sure the 12 merged files and every other local edit were rebased by hand onto the current heads. After the lift, watch `attest.json`: `sync:true` and a non-zero `latency.samples.publish`.
