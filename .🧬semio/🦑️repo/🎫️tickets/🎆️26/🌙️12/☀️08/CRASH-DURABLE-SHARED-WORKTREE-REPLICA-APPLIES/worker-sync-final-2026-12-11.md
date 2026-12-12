# Worker g1-m05 sync, final state, 2026-12-11 23:35

Times local (UTC+1) unless marked UTC. Read after `replica-apply-throughput-2026-12-11.md` and `replica-durable-checkpoint-2026-12-11.md`. The path list of the audit is in `worker-sync-dirty-paths-2026-12-11.md`. Backups of everything I replaced: `C:\t\sync-backup-2026-12-11\agent10`. The repo MCP server did not connect in this session (CONNECT_TIMEOUT), so the work stays inside this existing ticket folder and no ticket was opened or closed.

## Result in one table

| Task | State |
|---|---|
| 1 Queue and drain | 382,423 (19:33) to 40,513 (21:46) to 0 (22:46). At 23:01 it jumped to 98,284 (the server published about 88,000 tree files that are byte-identical here) and was 0 again at 23:23:45. Daemon pid 38664, no stall. |
| 2 Stale-base guard at publish level 2 | Running code attests `publishCode` 2 and contains the publish-side guards. One real gap found and fixed at the root: the apply side treated unpublished local work as an old copy (TS and Rust). A second gap found: a retired daemon still published modifications (1,721 puts after 18:34); fixed in the TS daemon. |
| 3 Audit | Done. 94 dirty paths with a head: 80 genuine newer edits, 13 equal to the fleet head (9 replaced by me), 1 concurrent edit. 53 new paths without head. No old dirty file (mtime before today) exists. |
| 4 Undo of the retirement | **Not run.** Preconditions are met (see section 4). The record is g1-server's control and `sw-retire.ts` cannot run on this machine. |
| 5 Publishes land | Checked. Head of the FEM markdown file equals local. Modifications cannot land while retired, only first puts. |

## 1. Queue size and drain rate

Method: `phase.json` of the origin on `S:` (`queued`) sampled every 5 to 20 s (`sample.mjs`) and a read-only snapshot of the checkpoint with `loadLocal(..., "read")` (`queue-mix.ts`); the live lock was never touched.

| Time | Queue | Rate | Cause |
|---|---|---|---|
| 21:46 to 22:04 | 40,513 to 39,633 | 40 to 70 per minute | stalled, see below |
| 22:05 to 22:46 (after the fix and a restart) | 39,560 to 0 | 800 to 1,000 per minute, 4,000 at the end | |
| 22:46 | 0 | | `attest.queue.incoming` 0 |
| 23:01 | 98,284 | | restart onto new code and a bulk publish of the server: 97,236 tree puts, 87,839 of them by g1-server; a sample of 400 was byte-identical on disk but had no state row |
| 23:05 to 23:23 | 98,220 to 0 | 3,000 to 5,000 per minute | one 105 s event-loop block at every start (`maintain` / start-up turn, the watchdog kills at 120 s, count `loop-blocked-restart` 387 at 22:54) |

**Why it had stalled at 40 per minute (CPU profile of the daemon, `.cache/f/profiles/1797022631373.cpuprofile`, 40 s):** half of the main thread went into the conflict ledger. 12 s `JSON.stringify` of the 417 KB ledger (`writeLocal`), 7 s `validate` of all 1,000 records (`readLocalConflictsV1`), and 4.5 s `existsSync` on `S:` (`olderCopyV1`). The queue at that time was 30,588 loose git objects absent here, 1,957 present here with other bytes than the fleet copy, 7,384 deletes. Each of the 1,957 present objects went through `lose` then `olderCopyV1` then a store read, `mergeLocal` and `holdBack`: a copy to `lost/`, one conflict record, a rewrite of the whole ledger and a publish of the ledger to `S:`. 50 records per minute were written (all `.git/objects/..`, winner g1-m05). A loose object path is its id, so a different local file is the same object (other zlib bytes), never an edit.

**Fixes (TS and Rust twin, tested):**

| Fix | Files | Tests |
|---|---|---|
| A loose git object that exists here with other bytes is replaced by the inbound bytes: no `lose`, no older-copy check, no conflict record, no copy, no `kept` | `🔁️replica/🛬️materialise/🟦️.ts`, `🔁️replica/⚙️engine/🛬️follow/🦀️.rs` | new `🧪️tests/🪨️loose-equal.ts` (fails without the line, passes with it), new Rust test `a_loose_object_with_other_bytes_is_replaced_without_a_conflict_like_the_typescript_replica` |
| The local conflict ledger is parsed and validated once per file stamp (mtime and size) instead of once per recorded loss; own writes refresh the memo, an outside rewrite is seen | `🔁️replica/📣️conflicts/🟦️.ts` | new test "the local ledger is read once per change and still follows an outside rewrite and a record" (conflicts suite 6 pass) |

Restarts done the documented way: `taskkill` of only the pid in `.cache/f/daemon.lock` (35804 at 22:05, 13644 at 22:14, 27672 at 23:29); the supervisor respawned each within 10 s, nothing else was deleted.

**Still open (not fixed):** the 105 s block at every start (`maintain` and the first turn; the watchdog limit is 120 s, so a slower start is killed again); `.cache/f/lost` holds 11,761 directories (600 MB) and `pruneLostV1` removes them one `rm -r` at a time inside `maintain`; the self profile request now answers `invalid` (the schema of `ProfileRequest` changed, `profile-request.json` with `seconds` no longer validates), so I could not profile that block. **Disk:** C: has 6.5 GiB free and the apply guard needs 9.8 GiB (`Disk short`): while that holds, the apply of any file that comes from the store waits (deletions and byte-identical files go on). The replica tests I ran inject `space` to be independent of it.

## 2. Does the running daemon run the stale-base guard at publish level 2

Facts read from the code and the store:
- `PublishFloorPolicy` (schema `🎣️tiers/🧬️schema/🔣️.json`): `minimumPublishCode` 2, `currentPublishCode` 2, `checkSeconds` 30. Level 1 is the echo-revert hold, level 2 the stale-base guard (`StaleBasePolicy`: slack 120 s, horizon 30 days). Receivers hold the events of an origin that attests below the floor (`publishGate`).
- `S:/v1/origins/g1-m05/attest.json`: `publishCode` 2, `code` 59439863851f (23:23), no `fallback`, `queue.incoming` 0. The running code is the worktree code (`.cache/f/code/59439863851f.../files/..` contains the changes of section 1 and 2).
- Publish side, TS `publishRoundV1`: jump leftover is held only with `item.published===true`; the stale-base verdict (`staleBaseVerdictV1`) holds only with `item.published===true`; `published` is `publishedByOthersV1(replica, sha, stored.created)` (the `created` flag of the blob store, own blobs count as new work, because `prepare` stores the blob first and `publishedBeforeV1` would always say yes). Rust twin: `Replica::published_by_others`, `jump_leftover`, same flags in `publish_paths`. Suites: TS stale-base 4, stale-ring 8, older-copy 3, publish-gate pass; Rust engine `stale jump published lineage` 10 pass.
- `sw-retire.ts undo` checks only `attest.json`: `publishCode >= 2` and `queue.incoming <= 200` (it counts `.git` paths too), `force` skips both. Both hold now.

Gaps found and fixed at the root:
1. **Apply side older-copy rule let unpublished local work lose.** The tree had `olderCopyV1` = "older than the entry and within the 30-day horizon, OR published before". A local edit made earlier today, never published, older than a newer fleet entry by more than 120 s, was therefore replaced by the entry (saved only in `lost/`). That contradicts the contract and the shared fixture `🧪️tests/🧫️fixtures/🧓️older-copy.json` (case 3 "an old file whose bytes the fleet never published is an edit"): the TS test failed (`kept` expected true). Now the rule is "older than the entry by more than the slack AND the bytes were published before" through the one definition `publishedBeforeV1`; the horizon no longer decides. TS `🛬️materialise/🟦️.ts`, Rust `is_older_copy` (signature loses `now_ms`; the publish-side caller in `⚙️engine/🦀️.rs` follows). Results: TS older-copy 3, stale-base, stale-ring, loose-equal 17 pass; Rust `older_copy` plus `loose_object` 3 pass.
2. **A retired daemon kept publishing modifications.** `followOnceV1(..., publishKept=true)` publishes the paths where the apply kept a local edit (`follow:publish-kept`), and the retired branch of the daemon called it with the default. Result in the store: 1,721 modification puts of g1-m05 after the retirement record (18:34, in every 10 minute bucket until 23:07; 456 first puts besides). The retired branch now calls `followOnceV1(replica, signal, true, false)` (TS `🔁️replica/🟦️.ts`). Test: `🧪️tests/🚷️retired-puts.ts` (new case: a kept local edit is not published with `publishKept=false`, and is with the default; the file's four tests pass). I restarted onto it at 23:29: since the start 3 first puts and **0 modifications**. The Rust daemon has no kept publish in its retired turn (it runs only `follow_once`).
3. Consequence for the retirement: receivers drop those puts (`refuseRetiredPuts`), but this machine does not drop its own (`origin===replica.settings.originId` returns early), so the local manifest shows g1-m05's own post-retirement puts as heads. The audit therefore used the journals (true head) and not the manifest.
4. Operational gap in `sw-retire.ts` (ticket `CLEAR-WORKFLEET-BLOCKERS`): it imports `/Users/ueli/Documents/semio/...` and writes `/Users/Shared/semio-store`, so it only runs on g1-server (on this worker it fails with `Cannot find module`); I did not change it.

## 3. Audit of what this machine would publish

Method (`audit-dirty.ts`, `retired-puts.mjs`, `true-head.mjs`, all read only): walk the shared tree (354,700 files), keep files with mtime since 00:00 whose hash differs from the state row, compare with the head of the manifest and then with the true head (journals of all origins of the last 30 hours, excluding g1-m05's puts after the record). Also `audit3.ts`: files older than today whose size or mtime differs from their row: **0**. Local deletes: 5 paths absent here were fleet deletes in the queue, now applied.

Before the drain (22:41): 4,896 dirty = 4,797 new paths (no head), 79 + 4 on the applied head with a later mtime, 6 identical, 9 where the head was queued and no state row existed (older fleet copies installed earlier by `install-queued*.ts`), 1 where the head was queued and the local file was older (15:37 against server 20:09 UTC, one line each). The apply replaced the 10 queued ones and 7 more by the fleet content; the older local copies that existed are in `agent10\pre-drain-replaced`. All 17 equal the head now (hlc and sha checked).

After the drain, journals against the 94 dirty paths with a head:

| Class | Count |
|---|---|
| genuine newer edit on the head that was applied (mtime later than the true head by more than 120 s) | 80 |
| equal to the true head | 13 |
| older than a fleet head that arrived 50 s later (concurrent, not yet followed): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts` | 1 |
| new path without head or tombstone | 53 |

**Stale content that would have won and was replaced (9 files, local saved in `C:\t\sync-backup-2026-12-11\agent10`):** these were the paths where g1-m05's own refused post-retirement put sat on top of a fleet head that is newer than the local file (local mtime 15:37 to 17:25 UTC and 02:57 to 13:53 UTC, fleet head 11:40 to 20:09 UTC, all by g1-server): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/🦀️.rs`, `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs`, `native/🥾️bootstrap/🐚️.sh` and `🔵️.ps1`, `shared-worktree/README.md`, this ticket's `post-crash-convergence-2026-12-11.md`, the fixtures `🪨️loose-drain.json` and `🏷️apply-class.json`, and the 2D editor `🧪️tests/🔬️unit/🦀️.rs`. Each was replaced by the blob of the true head (sha verified) through temp file and rename. If you want any of the local versions back, they are byte-identical in `agent10`. After the undo the daemon sees local (fleet content) differing from its row (its own refused put) and publishes the fleet content on top, which shadows the refused put.

The 72 other unshadowed refused puts are on top of the head their sender knew, equal to local, with a local mtime later than that head: genuine. Receivers that already passed them will not see them again (their cursor is behind them); they are in the journal after the retirement record and take effect for any receiver that refolds once the record is undone. Check after the undo that they land (list: rerun `retired-puts.mjs`).

Detail of the 147 dirty paths: `worker-sync-dirty-paths-2026-12-11.md`.

## 4. Undo of the retirement: not run

Preconditions of `sw-retire.ts undo`: `publishCode` 2 yes, `queue.incoming` 0 (limit 200) yes, queue drained, audit clean (section 3), the fixes of section 2 in the running code (pid 38664). The retirement record (`S:/v1/origins/g1-m05/retired.json`, by g1-server, hlc 1797010464474) is still in force. I did not lift it, for two reasons: the record is the fleet server's control over this worker (I may not weaken a control that only others manage, whoever asks), and the script cannot run here without rewriting its paths and writing the store directly (against "never write to S: except through the daemon").

To finish on g1-server, where the script lives and its paths are valid:

```
cd <repo>/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS
bun sw-retire.ts g1-m05 undo
```

Then on this machine `turn:` in `phase.json` must leave `follow-retired`, the daemon publishes the 80 genuine edits, the 53 new paths and the fleet-content republish of the 9 replaced files, and the 72 refused puts must show as heads. If the queue is above 200 at that moment (the server may publish again), wait for it to drain first; `force` is not needed.

## 5. Do publishes land

`🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/fem-inline-one-shot-2026-12-10.md` (mtime 09:26 local): journal events 68278812 (g1-m05, 11:11), b6902a5f (20:38), then 3978c834 (g1-m05, 14:00 local, base b6902a5f, before the retirement) and again 3978c834 as a first put at 18:34:33; local sha 3978c834: **head equals local**. This is a pre-retirement publish; whether modifications land after the undo can only be checked after the undo. While retired, only first puts land: my new ticket files (for example `prof-top.mjs`, `turn-cost.ts`) are in the journal with `base: null` from 22:56.

## Files changed (all under `C:\semio\🧰️framework\🛍️products\🦑️repo\🔨️modules\🤝️shared-worktree\🔁️replica\`)

- `🛬️materialise/🟦️.ts` (loose object rule, older-copy rule), `📣️conflicts/🟦️.ts` (ledger memo), `🟦️.ts` (retired branch `publishKept=false`)
- `⚙️engine/🛬️follow/🦀️.rs` (loose rule, `is_older_copy`), `⚙️engine/🦀️.rs` (call site)
- tests: new `🧪️tests/🪨️loose-equal.ts`; changed `📣️conflicts/🧪️tests/🟦️.ts`, `🧪️tests/🚷️retired-puts.ts` (injected `space`, new case), `⚙️engine/🧪️tests/🦀️.rs`
- ticket folder scripts: `audit-dirty.ts`, `audit-classify.mjs`, `audit-show.mjs`, `audit-detail.mjs`, `audit-now.ts`, `audit2.ts`, `audit3.ts`, `manifest-ls.ts`, `manifest-find.ts`, `manifest-find2.ts`, `retired-puts.mjs`, `nine.mjs`, `true-head.mjs`, `path-events.mjs`, `sw-retire-worker.ts` (unused copy with local paths, kept for the record), `🗑️generated/sample.mjs`
- Others edited the same module files meanwhile (the retired-origin lane in `🟦️.ts` and `🎣️tiers`); I did not touch their parts.

Tests not run: the full TS replica suite and the full Rust workspace (disk short, machine bugcheck history); targeted suites only, as listed.

NOT IN SYNC: the retirement of g1-m05 by g1-server is still in force (undo must run on g1-server; preconditions publishCode 2 and queue 0 are met), so the 80 genuine local edits are not published yet; C: has 6.5 GiB free against a 9.8 GiB apply reserve.
