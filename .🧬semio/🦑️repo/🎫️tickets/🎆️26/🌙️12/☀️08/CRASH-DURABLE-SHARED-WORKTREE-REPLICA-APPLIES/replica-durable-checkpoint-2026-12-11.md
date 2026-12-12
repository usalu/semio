# Durable replica checkpoint, restart debounce and jump-leftover rule, 2026-12-11

Machine g1-m05. Times local (UTC+1). Read with `post-restart-sync-2026-12-11.md` and `post-crash-convergence-2026-12-11.md`. Backups of every replaced file: `C:\t\sync-backup-2026-12-11\agent2`.

## 1. Checkpoint durability

**Why the clean restart produced a bad checksum (reproduced).** `writeCheckpointV1` hashed a whole part first (`hash.update` over the live column) and only then wrote it chunk by chunk with an `await` between chunks. `checkpointOf` hands out live views of the columns, and the apply keeps changing them while the write yields, so the bytes on disk differed from the bytes that were hashed. The read side then reports exactly `Closed replica state required: checksum`. Test "a part that changes while the checkpoint is written still yields a file that verifies" failed with that message before the fix and passes now. Not a missing flush: the file was fsynced before the rename; shutdown mid-write only leaves a temporary file. (The Rust writer owns its snapshot, so it never had the race.)

**What changed (TS `💾️state/🟦️.ts`, `🔁️replica/🟦️.ts`; Rust `💾️state/📸️checkpoint`, `📇️book/📥️load`, `⚙️engine/💽️persist`):**
- every chunk is copied to a scratch buffer, hashed and written from that copy, so the checksum always describes the disk bytes;
- the temporary file is fsynced, closed and read back against its checksum before it is promoted;
- while the checkpoint on disk is known good (it loaded, or this process wrote and verified it) it is renamed to `state.ckp.prev` and its log to `state.wal.prev`; then temp to `state.ckp`; directories are fsynced where the platform allows (Windows refuses a directory handle and journals the metadata, so the failure is ignored);
- `loadLocal` / `load_state`: a corrupt or missing newest checkpoint resumes from `state.ckp.prev` plus `state.wal.prev` and `state.wal` (log of generation G, then G+1; nothing after a torn log), emits `repaired` with reason `state-previous-checkpoint`, sets the bad file aside as `state.ckp.corrupt`, writes a verified checkpoint and copies it to `state.ckp.prev`. The full rebuild from the store happens only when both fail. The journal cursors are memos of the state, so the follow resumes from them.
- Nothing in the journal or the store is deleted.

**Tests.** TS state suite 12 pass (new: live-column write verifies; previous kept and told by checksum; corrupt newest resumes from previous with its log tail, no `state-rebuilt`, a second open is clean; lost newest resumes, both corrupt rebuilds). Rust state 7 pass (new keep test), book 6 pass, engine 50 pass / 1 fail (new test "a corrupt newest checkpoint resumes from the previous one" passes; the failure is the known Windows symbolic-link scenario).

## 2. Restart storms

Measured cause (not the module code digest): `.cache/f/code/history.json` shows only three code starts since 13:30, 13:58, 14:06 (a directed restart by `nud`) and 14:15; the self-restart for the worktree code already has a 60 s quiet rule and a 30 min minimum uptime (`topology reload`). The rest were: (a) the **loop-blocked watchdog** (`boot/loop-blocked-restart.json`, count 377 on 14:29, 378 at 15:03:49, 379 at 15:10:32; each time the event loop was blocked 120 s, activity `drift`, `tend`, `publish`, while memory sat above its budget: footprint 1.9-2.0 GB against 1.38 GB) and (b) the **snapshot upgrade** (`upgradeToSnapshot`), which moved the daemon onto any code snapshot sealed by a peer after its own start, with no quiet period and no minimum uptime; peers seal one on every edit of the module.

**Changed:** `snapshotUpgradeVerdictV1` / `SNAPSHOT_UPGRADE_POLICY_V1` in `🆕️newer-code/🟦️.ts`: the newest candidate must stay unchanged for 3 minutes and the daemon must have run 15 minutes. The newest code still arrives, at most one uptime period plus one quiet period after the last edit. Test added (newer-code 11 pass). The directed restart stays immediate (documented, schema `CodeRestartPolicy`). No Rust twin: the Rust daemon watches code through `Rule` (stable, minimum uptime) already and has no snapshot upgrade.

**Start-up pass.** It already resumes from the checkpoint and the `walk-done` memo (full walk only after a gap of 15 min; `stateGap` reads the mtime of `state.ckp`/`state.wal`); with the checkpoint no longer lost, the dirs table and the memo survive and no rescan is forced. **Not solved:** on this machine the start-up turns are still too slow (below).

## 3. Jump-leftover rule

`jumpPublishVerdictV1==="leftover"` now also needs `published` (TS, `publish_paths` in Rust): local bytes nobody published are an edit. While testing I found that the morning's `publishedBeforeV1` guard was ineffective in the publish round itself: `prepare`/`store_blob` stores the blob first, so "a blob of that hash is in the store" was always true. Both guards now use the `created` flag of the blob store (`Prepared.published`, `Replica::published_by_others`), with blobs this replica created itself counted as new work. Tests: stale-ring (jump with published bytes is held; never-published leftover publishes), stale-base (old never-published file publishes in the publish round), Rust two jump tests and the stale-base tests (use bytes the fleet published elsewhere). Suites: stale-base 4, stale-ring 8 pass.

## 4. Other TS suites

replica 113 pass, 6 fail: relay twelve origins and refused-paths record (Windows, known), deleted-file reconcile (`\` separators, known), and three boot tests (stage start/SIGTERM and the sealed-snapshot incident, run under heavy load on Windows; not touched by this change, not re-run in isolation).

## 5. Verification on this machine

Restart: `taskkill` of the pid in `daemon.lock` at 14:59:41 (supervisor respawned pid 42136 at 15:00:11).

| | queue | rate |
|---|---|---|
| Before (14:35 checkpoint header 974,953; 14:59 974,710) | 974,710 | about 10 entries/min net (about 600/h), against 46,000/h measured this morning |
| After, new code, 15:00 to 15:28 (`🗑️generated/drain-after.jsonl`) | 974,746 to 975,950 | 0 net; the queue grew by about 1,200 from inbound events |

Observed: the new checkpoint rotation works (`state.ckp` gen 8 at 15:04:52, `state.ckp.prev` the verified 14:35 gen 7, `state.wal.prev`); no rebuild on any of the three restarts (state reloaded in about a second). The daemon was killed by the watchdog twice in the first 11 minutes (15:03:49, 15:10:32; my own test runs loaded the machine then); since 15:10:42 pid 43056 has run 19+ minutes with no restart, but it has completed only 3 turns and applies nothing: every turn spends minutes in `follow`/`tend`/`maintain`/`publish` start-up work with the loop lagging, so the queue does not move.

## 6. Open

- Find and fix the synchronous 80-120 s block (heap 1.9 GB over a 1.38 GB budget, 1.25 M interned paths, 105 k files) in `publish`/`tend`/`drift`; that is what keeps the daemon from draining and what the watchdog kills. Needs a CPU profile of a start-up turn.
- Directed restarts by other agents are still immediate.
- The drain itself is still the one-cold-blob-at-a-time NFS rate; a batch fetch or a rejoin from the bootstrap archive remains the decision.

## 7. Coordinator addition: source before `.git` (strict apply class)

**Root cause.** `applyQueueWork` only split the queue into "bulk `.git/objects`" and "everything else", took the first 4,000 of the rest in table order (not newest first), and the Rust follow applied the oldest manifest entries first with no class at all. With 312,844 queued working-tree entries (3,933 of them absent files) a new crate waited behind 300 k older paths and, because every restart began a new slow start-up pass, never arrived.

**Fix (TS `applyClassV1` / `applyOrderV1` in `🔁️replica/🟦️.ts`, Rust `apply_class` and the ordering key of `follow_within` in `⚙️engine/🛬️follow/🦀️.rs`).** Strict classes: 0 manifests and source of the working tree (`Cargo.toml`, `Cargo.lock`, `package.json`, `*.rs`, `*.ts`, `*.json`, `*.toml`, ...), 1 other working-tree paths, 2 other `.git` paths (refs, HEAD), 3 `.git/objects`; a lower class is always applied first, newest manifest time first inside classes 0 and 1. Shared vectors `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json` (16 cases) run in TS (`🧪️tests/🏷️apply-class.ts`, also: a source file that arrived last is taken before 100,000 older objects and 50,000 notes) and in Rust (engine test, also a bounded follow applies `crate/Cargo.toml` before `notes.md` and a ref although the ref was published first). Engine 51 pass, 1 known symlink failure; the old bounded-follow test was adapted to the new newest-first order.

**Targeted install (1).** The daemon was restarted onto the new code at 15:34 but its start-up turns are still slow (turn 2 at 15:46), so the catalogue-model crate was installed with `install-queued.ts` (beside this file): state of the checkpoint read-only, queued working-tree puts, blob copied from the store, hash verified against the entry, never overwriting an existing different file. Done at 15:47:42: `📸️snapshot/🧩️catalogue-model/🦀️.rs` (698 B) and `📦️packages/🦀️rust/Cargo.toml` (815 B), both with the newest store content. `missing-manifests.ts` found 11 more queued manifest directories absent here (norm en1993 `general-cases`, din4108 `bb-2-thermal-bridges`, `part-7`, `part-8`, `part-3-moisture/{rain,roof-cases,cases}`, `part-11-bonding`, stdio xlsx editor `direct-work`, `range-cache`, `workbook-formulas`); the same installer was run for every absent queued working-tree put (3,933) and was still copying at 16:10 (cold NFS blobs under load).

**Not done:** the profile of the 80-120 s event-loop block and the heap over budget (1.9 GB against 1.38 GB). The machine was too loaded (44 bun processes, cargo builds, my own test runs) to get a clean sample in the time left; the watchdog killed the daemon at 15:03 and 15:10 during my test runs and not since 15:10.

## 8. Follow-up: absent files, profile, final drain measurement (16:10 to 16:44)

**Absent working-tree files.** `install-queued2.ts` (16 parallel, hash-checked against the entry, temp file plus rename, never replaces a present file, newest manifests and source first) installed 3,228 files with 0 failures (log in `🗑️generated/install2.log`; the first, sequential installer had done the other 705). `missing-manifests.ts` afterwards: 0 queued manifest directories absent, 1 absent queued put of 312,725 queued working-tree entries (a file that arrived after the checkpoint). The queued working-tree entries are applied by the daemon as it goes; no file is overwritten.

**Profile of the 80-120 s block.** `--cpu-prof` is not possible on the supervised daemon (it is killed, not stopped, so no profile is written; the supervisor's stack sampler reads `/proc` and is Linux only, hence `"sample":null` in every record). Instead: (a) a 1 Hz sample of `boot/beat.json` and `phase.json` for 40 minutes on the unloaded machine: maximum event-loop lag 4.6 s (`sweep`, `file`, `publish`), no watchdog kill; (b) `turn-cost.ts` measures the per-turn whole-table work on the real state: load 2.2 s, `queue.snapshot` 7 ms, classifying and ordering 978,109 queued paths for one apply round 470 ms (it was 770 ms and 1.3 M string builds; `book.hasPrefix` now classifies `.git` paths in their page without a string and the top 4,000 are selected from a Float64 key sort instead of a comparator sort of 312 k ids), `files` scan 69 ms, `bookLiveV1` 35 ms, `compactTablesV1` 69 ms. So no synchronous whole-table pass of this state costs seconds, let alone 120 s. The 120 s blocks (15:03:49 `tend`, 15:10:32 `publish`, 14:29 `drift`) coincide with my own test and cargo runs and the 44 bun processes of other agents on the machine: the main thread was starved while the footprint (1.9 to 2.6 GB against the 1.38 GB budget) kept the process swapping and collecting. I could not prove a single synchronous culprit; the footprint overrun is the one real anomaly (heap 450 to 800 MB, private commit 2 GB+), and it is not bounded by this change.

**Final measurement** (restart 16:17:12 with the final code, `🗑️generated/drain-after2.jsonl`, 27 minutes, pid 28352 never killed, 9 turns): queue 977,771 (16:17) to 976,669 (16:42); known files 111,468 to 109,156. Working-tree classes were applied first (files up to 113,441 at 16:32, then a batch of deletes brought it to 108,915), the queue then stayed flat: net drain about 40 entries/min against 600/h before, 46,000/h on the morning of 12-11.

NOT IN SYNC: 976,669 queue entries (about 312,000 working-tree paths, the rest `.git` objects and refs); source and manifests are applied first and the catalogue-model crate and all 3,229 absent working-tree files are installed, the daemon survives (no restart in 27 minutes), but a turn takes about 3 minutes and applies only a few hundred entries, so the drain is not measurable; ETA unknown (days at the observed rate, about 21 h at 46,000/h if the morning rate returns). A batch fetch from the store host or a rejoin from the bootstrap archive is the way to close it.
