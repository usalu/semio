# Replica apply throughput, offline benchmark, root causes and drain, 2026-12-11

Machine g1-m05 (Windows, TS daemon under bun). Times local (UTC+1). Read after `replica-durable-checkpoint-2026-12-11.md`. Benchmark scripts in this folder (`bench-*.ts`, `prof-*.mjs`, `verify-mine.py`); the offline sandbox `C:\t\rpb` is deleted. Backups of replaced files: `C:\t\sync-backup-2026-12-11\agent3`.

## 1. Offline benchmark

`bench-prep.ts` copies the real checkpoint and WAL (`state.ckp`, `state.wal`, `machine.json`) to `C:\t\rpb\wt\.cache\f`, the working-tree files of the first 4,000 apply entries into that worktree (byte-identical puts), links `.git/objects/pack` to the real pack directory (read only) and builds a store `C:\t\rpb\store` whose `blobs`, `heads`, `snapshots` and every other origin are symbolic links to `S:` and whose own origin is a local copy (nothing is ever written to `S:` or the live `.cache/f`). `bench-run.ts` opens the replica in process (`openReplicaV1`, `lock:false`) and runs `followOnceV1` / `applyQueue` turns with wall time per awaited phase (`applyPhaseOf` labels) and, under `bun --cpu-prof`, a CPU profile; `prof-top.mjs`, `prof-incl.mjs`, `prof-tree.mjs`, `prof-callers.mjs` read the profiles. Queue of the copy: 976,667 entries.

Queue mix: 260,259 working-tree puts, 108,041 links, 60,046 working-tree deletes, 538,370 loose-object puts, 7,384 object deletes, 266 pack deletes, 13 pack puts, 39 other `.git`; plus 119,322 `.cache/f/index/` registers that go to the git stage apply.

## 2. Where the per-entry cost goes (measured)

| Class | Cost | Source |
|---|---|---|
| byte-identical working-tree put / local delete | 1.7 ms CPU (lstat, one local read and hash, one state row), about 7 ms wall; 110 to 150 entries/s at concurrency 8, about 195/s at 32 | bench turn 0: 2,213 applied in 15 s budget; 3.8 s CPU in `materialiseWork` |
| loose object absent here, not in a pack | one cold blob read from `S:`: p50 756 ms, p90 1.9 s, max 3.4 s serial; the share is capped at 14 to 18 blobs/s at concurrency 8, 32 and 96 alike (about 900/min) | `bench-nfs.ts`, `bench-nfs2.ts` |
| loose object that the 8.5 GB local kept pack already holds | 5,007 of 5,333 sampled queued objects (94 %) are in that pack (`git cat-file --batch-check`); with the pack witness live an absorb is one table lookup and one state row (about 4 microseconds, 220,000/s) | `bench-oids.ts`, `bench-absorb.ts` |
| `follow:ingest`, `refreshIgnore`, heads | 0.2 to 3 s per turn | phase wall times |
| state persistence | one `persist` per turn (checkpoint write 205 ms, WAL 6 to 18 MB), never per entry | `persistMs` of every bench turn |
| JSON / large tables | `loadLocal` 1.5 to 12 s once per start; queue snapshot 7 ms, class order of 978,109 paths 470 ms per round, `pending` of the 119,322 stage registers 170 to 250 ms | `turn-cost.ts`, `bench-pending.ts` |
| heap / GC | 438 to 800 MB right after open, about 300 MB of garbage per turn (strings of 976,000 names), footprint 2.0 to 2.6 GB in the daemon; no leak, no quadratic scan found | bench `heapMB` |

So neither fsync per entry, nor per-entry state writes, nor JSON, nor a quadratic scan costs the turn; the three real causes are in section 3.

## 3. Root causes (live daemon, 1 Hz and 2 s samples of `phase.json`, plus the first CPU profile of the supervised daemon)

1. **The drain loop never looped.** `followOnceV1` repeated ingest and apply rounds only while the last round was "saturated" (`applied+dropped >= 4000`), but a round ends at the 15 s apply budget (`applyMilliseconds`) long before 4,000 entries at the NFS rate, so one round of at most 15 s ran per turn. While any local edit waits (always true on a machine edited all day by agents) the inbound slice was additionally 2 s per turn (`Publish.inboundSliceMilliseconds`) and the drain stopped after the first round. A turn lasts 5 to 10 minutes (publish), so the apply got well under 5 % of the time: 40 entries/min.
2. **Every queued loose object cost a store read although 94 % are in the local pack.** The loose-object witness (kept fleet pack, `.pack`/`.idx`/`.keep` applied here) was off: the four pack rows were queued (state rebuilt), the 8.5 GB pack must be hashed once to be applied (24 s warm, 100 s cold) and they sat in class 3 behind 312,000 working-tree entries. Each object then took one cold NFS read (0.75 s, 14 to 18/s ceiling) instead of a table lookup.
3. **The turn itself is long and mostly outside the apply** (all from `phase.json` samples of the old code): `turn:catch-up` 3 minutes at every start; `publish:outbound` 4 to 8 minutes of `publish:prepare` (hash and copy of local edits to `S:` with `copyHashedV1`, 59 s of 168 s CPU in the profile, 44 s of it `hash.update`) and `publish:append` 30 s per round; `publish:kinds` (`fleetProtocolV1`: 20 origins read one after the other, two NFS calls each, every 30 s) was open in 18 of 88 samples. The profile of the first 150 s after a start shows `spellingV1`/`gitGuardsV1` (three `git ls-files` runs and the spelling of every tracked path, 52 s) and the watcher listener (`ignoreWatchEventV1`, 14 to 29 s) competing for the one thread; sidecar ticks do synchronous reads from the store and lease renames (34 s per 168 s).

## 4. Fixes (TS and Rust twin, each with a test)

| Fix | TS | Rust twin | Test |
|---|---|---|---|
| A budget-cut or full round is saturated (`Applied.full`), so the turn goes on to the drain budget | `applyQueueWork`, `followOnceV1` | the pure rule already existed (`follow_drain_due`) | `🌊️drain.ts` "a round that the apply budget cut is saturated"; fixture `🌊️drain.json` text |
| Drain budget 45 s to 120 s; while at least 10,000 entries wait the inbound slice is 90 s instead of 2 s, and a pending local edit ends the drain only once that slice is used (`inboundSliceV1`, schema `Publish.backlogEntries`, `backlogSliceMilliseconds`) | `🟦️.ts`, `🧬️schema` | `rules::inbound_slice`, `FOLLOW_DRAIN_BUDGET_MILLISECONDS` | shared fixture `⏳️inbound-slice.json` in `⏳️inbound-slice.ts` and the engine test |
| Kept packs first: the files of `.git/objects/pack/` are applied before everything else (class 0, first in the order), so the pack rows are live and the witness works | `applyClassV1`, `applyOrderV1` | `apply_class`, `apply_key` | `🏷️apply-class.ts`, `apply-class.json` (cases and an order vector) |
| One absorb pass per apply round: every queued loose object that is absent here and held by a witness pack (fleet pack, or a kept pack only this machine holds) becomes a state row and leaves the queue, no store read; the disk is listed once (256 fan-out directories) so present objects stay with the apply | `absorbQueuedLooseV1`, `localWitnessStemsV1`, `localWitnessV1` (schema `LocalWitnessFacts`, shared vectors `localWitnesses`) | `absorb_queued_loose`, `local_witness_stems`, `local_witness` | `🪨️loose-local.ts`, `🪨️loose-drain.ts`, Python oracle, packgate and engine tests |
| Apply concurrency 8 to 24 (`APPLY_CONCURRENCY_V1`); the queue filter no longer builds 976,000 names (`hasPrefix`) | `applyQueueWork` | | measured 1.6x on identical puts |
| `fleetProtocolV1` reads 16 origins at once and a stale answer is returned at once while one background read renews it | `📶️protocol/🟦️.ts` | (TS only, no Rust protocol reader) | `📶️protocol-cache.ts` |
| Guards of the worktree (`gitGuardsV1`) take at most 20 % of the time (`nextDelayV1` with their measured cost) | `🩺️attest/🟦️.ts` | | `🛡️guards-duty.ts` |
| An older file counts as a stale copy on apply only when the fleet published its bytes before (`publishedBeforeV1`); bytes nobody published are an edit however old the file is (the same rule agent2 added on the publish side) | `🛬️materialise` | `published_before` in `put` | `🧓️older-copy.ts` and the shared fixture (new case), engine test |
| New labels `publish:prepare`, `publish:acts`, `apply:absorb`; opt-in self profile: `.cache/f/profile-request.json` `{"seconds":n}` writes `.cache/f/profiles/<ms>.cpuprofile` of the running (supervised) daemon (`node:inspector`, works under bun) | `🔬️profile/🟦️.ts`, `runV1` | | `🔬️profile.ts` |

Tests run here: TS packgate/loose/protocol/profile/guards/older-copy/apply-class/drain/inbound-slice/stale-base/stale-ring/state suites pass; Rust packgate 9 pass, engine 54 pass and 3 fail (`every_scenario_reaches_the_expected_trees`: the Windows symbolic-link scenario, known; `the_python_reference_model_agrees`: its model of the bounded follow still applies the oldest paths first, which another agent's newest-first order change made stale and is not touched here; a third, `a_corrupt_newest_checkpoint_resumes_from_the_previous_one`, failed only until the displaced `💽️persist/🦀️.rs` was restored, see section 6, and passes).

## 5. Restart and measurement

Restart the documented way each time: `taskkill` of only the pid in `.cache/f/daemon.lock` (the supervisor respawned the daemon within 10 s every time; nothing was deleted, no journal segment, no store content, publish floor and protocol version untouched). Sampler: `phase.json` of the origin on `S:` plus `boot/beat.json` every 20 s.

| Run (pid) | Code | Queue | Rate |
|---|---|---|---|
| before (this morning, 16:17 to 16:42, earlier report) | old | 977,771 to 976,669 | 40 entries/min, one turn about 3 min |
| 17:51 (25556) | drain loop, witness stems, class order, protocol, no absorb pass | 978,138 to 978,133 in 13 minutes | the first turn alone took 13 minutes: `turn:catch-up` 3 min, then the 8.5 GB pack hashed cold (100+ s), then publish; no entry of the queue moved except the five pack rows |
| 18:04 (46592) | plus `absorbQueuedLooseV1` | 978,138 to 903,889 in the first follow (18:07:22), to 499,307 in the second (18:11:44) | **479,000 loose objects absorbed in 7.5 minutes (64,000/min), no store read**; the queue left is 312,000 working-tree entries |
| 18:37 (24148) | plus inbound backlog slice, older-copy guard | 499,766 to 487,943 in 13 minutes, then stuck 16 minutes | stuck in `apply:stage-inputs`: one 1.4 GB `.git/cursor/crepe/*/postings.bin` copy from `S:` held the pool (head-of-line blocking, fixed by `splitLargeV1`) |
| **19:01 (5620, then 35476 after a self restart at 19:28), final code** | everything in section 4 | **487,953 (19:01:00) to 382,423 (19:33:16)** | **3,270 entries/min over 32.3 minutes, 5,000/min over the last 10; 14 turns, no kill, no loop block (lag 10 to 250 ms)** |

Total: 978,138 at 17:51 to 382,423 at 19:33 (596,000 entries in 102 minutes) against 40/min before. ETA at the measured 3,270/min: about 117 minutes (about 21:30); at 5,000/min about 77 minutes. What is left is working-tree entries (puts, links, deletes) at the rate of the local volume (110 to 240/s while the apply runs), so the queue should keep falling at this speed; the loose objects that no local pack holds (about 6 %, 32,000) still cost one cold NFS read each (about 900/min at best), which adds about 35 minutes of apply time on top.

Not fixed: the footprint is still 2.0 to 2.4 GB against the 1.38 GB budget (heap 800 to 990 MB; the garbage of a round of 976,000 names is gone, the tables and the 16 workers of the pools are not); the first turn after every start still takes minutes (`turn:catch-up`).

**Important finding: this machine is retired.** `S:/v1/origins/g1-m05/retired.json`: `by g1-server`, hlc `1797010464474` (18:34): "stale-base-write: old publisher code with a snapshot-jumped, half-applied tree republishes old file contents over newer edits (lane SW); paused until it runs the stale-base guard (publish level 2). Undo: bun sw-retire.ts g1-m05 undo". The daemon is therefore follow-only since 18:34 (`turn:follow-retired`) and publishes nothing: the local edits of every agent on this machine (including this work) stay unpublished and are exposed to the displacements of section 6. The guard the record asks for is back in the code (section 6: `publishedBeforeV1` and the published conditions of the jump and stale-base rules were lost from the tree and are restored), and the apply side now has the same rule. Not undone here (it is the operator's switch, and it changes what the fleet accepts from this machine); once the queue is drained the retirement should be undone so that the edits publish.


## 6. Incident found on the way: displaced files

The fleet server republished older content of module files with fresh hlc (and another agent published newer versions of the apply-order files), so local edits that had not been published (publish is fenced behind the inbound entries) were displaced into `.cache/f/lost`. Found and repaired:
- `🔁️replica/🟦️.ts` had lost agent2's whole durable-checkpoint and published-before work (15:33 version, `lost/1796994759136-000000-g1-server`): restored by three-way merge (base the 14:37 backup, theirs the lost copy, ours the current file); the daemon had been writing checkpoints without `state.ckp.prev` rotation meanwhile (it rotates again, `state.ckp.prev` 18:07).
- `⚙️engine/💽️persist/🦀️.rs` (agent2, displaced 16:20): restored from `lost/1797002422068-000000-g1-server`.
- My own edits of `🟦️.ts`, `🛬️follow/🦀️.rs`, the engine tests, `apply-class.json`, `apply-class.ts` were displaced at 17:36, 17:42, 17:50 and 18:16 (g1-m03 and g1-server) and re-applied on top of the newer versions of the other agent (class order `apply_key`, `orders` vectors, `counter`). `verify-mine.py` checks every file of this work for its markers; masters are in `C:\t\rpb\mine` until deleted.
- Until the local edits publish they stay at risk; the apply-side guard above and a drained queue (no `store-ahead` fence) are the fix.

## 7. Open

- A turn is still 4 to 6 minutes, dominated by `publish:prepare` (hash and upload of local edits to `S:`), the sidecar ticks (synchronous store reads) and the watcher's ignore matching; a second thread or worker for the apply drain, with its own budget, is the next step.
- The Rust daemon has no protocol reader and its follow slice is the pace knob `followSliceMilliseconds`; `inbound_slice` is there for it to adopt.

NOT IN SYNC: 382,423 queue entries at 19:33 (976,667 at 17:51), draining 3,270/min over 32 min (5,000/min lately), ETA about 2 h (about 21:30); the machine is retired by g1-server since 18:34 (follow only, local edits unpublished) and the heap is 2.0 to 2.4 GB over the 1.38 GB budget
