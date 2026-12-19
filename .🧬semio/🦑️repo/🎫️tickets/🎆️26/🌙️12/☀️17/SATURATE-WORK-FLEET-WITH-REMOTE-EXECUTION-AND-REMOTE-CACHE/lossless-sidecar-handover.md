# Lossless hand-over of the scheduler and the cache sidecar (2026-12-19, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RE` = `BUILD/🌐️remote-execution`, `SC` = `RE/🛰️sidecar`, `SCH` = `RE/🗓️scheduler`, `RC` = `BUILD/🌐️remote-cache`.
Raw data: `🗑️generated/handover/` (`check.log` of the cold run, `cache-health.log`, `typecheck*.log`, `promote-1.log`); scripts `handover-cold-check.sh`, `handover-probe.sh`, `handover-stats.py`, `lossless-promote.sh`. Receipts are read with `handover-stats.py FROM TO [LANE]` over `.cache/b/r/m/u/x/offload.jsonl` (one row per offload attempt of the unit-cache wrapper).

## 1. What the premise got wrong, and what was really lossy

The scheduler log line `cancelled N` is a counter of the process life, not of a restart: `cancelled 47` at 23:54 was 21 minutes of the old process (the counter of the successor starts at 0). Most of it is requesters that gave up on their own: an executing action is cancelled when its client leaves (deadline floor 30 s, queue limit 8 s, a local compile that won), so the number says nothing about restarts. The scheduler already had a journal, workers that return with their tasks and clients that ride out an outage and re-attach by operation name (`executeOffloadV1`, `rideThroughMilliseconds` 60 s); a hand-over at 01:03:44 lost nothing.

The three real losses, found in the logs of the hand-overs of this session:

| Loss | Evidence | Cause |
|---|---|---|
| Placement of the whole fleet froze for the grace (60 s) after a scheduler hand-over | 01:14:44 hand-over: successor `restored 6, resumed 5`, `cancelled 30 (before start 30)` and `0 assignments` in its first minute, queue wait max 16 287 ms, receipts of that minute: 21 `queue-timeout` declines; the line `retried: Its worker did not return after the scheduler restarted` came exactly 60 s after the start | `dispatch()` returned while any restored executing operation waited for its worker (`holdUntil`): one missing worker held all placement |
| The final operation table was not handed over | 01:14:44: `restored 5 operations from the journal`, the old process held one more (`handoff: 1 of 5`) | the successor read the journal at its start, the old process went on accepting requests until it ended, and its journal writes were suppressed (superseded) |
| Cache successor listened before its index was read | 23:40 restart: 24 000 entries, event loop stalled 7.8 s, 120 `Content store answered 503`; 21:48 and 22:46 restarts: 72 and 74 `offer preparation` timeouts per burst | the successor opened with `startupScan: "background"`; the kernel hands new connections to the newest listener, so the predecessor was bypassed while the successor still read from disk |

On top: a restart is triggered by any edit in the import closure. The scheduler's closure contains the readiness role (`🚦️ready/`, 20 files, edited all day) because the dispatcher imports it statically for the launcher; the 23:33 and 23:54 restarts were triggered by `🚦️ready/🧬️schema/🔣️.json`, which neither the scheduler nor the cache ever runs.

## 2. Changes (schema first, vectors plus independent oracle)

### Scheduler (`SCH`, `SC/🗓️scheduler`, `RE/🖥️server`)
- `SCH/🟦️.ts` `dispatch()`: the global hold is gone. `holdsRestored(registration)` holds back only the machine a restored executing operation is bound to, until the grace ends; every other machine takes work at once. A machine that registers again without the task gives it back to the queue at once (`Its worker returned without the task`, seen live 01:20:46 within 1 s, was 60 s).
- `SCH/📓️journal/🟦️.ts`: `schedulerHandoffPathV1`, `writeSchedulerHandoffV1`, `takeSchedulerHandoffV1` (taken once, removed, stale or damaged is no table), `readSchedulerJournalWriterV1`.
- `SC/🗓️scheduler/🟦️.ts`: the replaced process writes its final operation table (`build-scheduler.operations.handoff.<pid>.json`) as the first act of its shutdown, before its streams end; the successor (`SEMIO_SIDECAR_SUCCESSOR`) takes it within `handoff.waitSeconds` (120, poll 50 ms) and restores what its journal read did not have.
- `SCH/🟦️.ts` `expectHandoff/handoffPending` and `RE/🖥️server/🟦️.ts` `WaitExecution`: a requester that asks for a name the successor does not know yet is held for at most 3 s until the table is taken, instead of `NOT_FOUND` (the client then re-submits the same action and joins it, as before).
- Clients need no change: Execute and WaitExecution streams already reconnect with jittered back-off, re-attach by name, and submit again on an unknown name.

### Cache (`SC/🗄️cache`, `RC`, `RE/🚀️offload`)
- `SC/🗄️cache/🟦️.ts`: a successor (`SEMIO_SIDECAR_SUCCESSOR=1`) opens with `startupScan: successorScan` (`await`, in `Restart.const.cache.successorScan` of `SC/🧬️schema/🔣️.json`): restore of the snapshot, full scan, then the listener. The predecessor serves until `listening`; a cold start keeps `background`. Live 01:15:21 to 01:15:36: `index read (31 138 entries)` 15 s after the successor started, then `listens`; 01:00:18 to 01:01:07: 49 s of reading, no 503.
- `RE/🚀️offload/🟦️.ts` `probeCacheHealthV1(..., {retryUnreachable, retryMilliseconds})` and `limits.cacheRestartKnownMilliseconds` (600 000, `RE/🚀️offload/🧬️schema/🔣️.json`): when the cache answered its health route within 10 minutes (memo `reachable`), a refused or silent connection is taken for a restart in progress and asked again every `cacheHealthRetryMilliseconds` until the probe's own deadline (15 s scaled by load) instead of declining the unit and writing the 3 s decline memo; a cache that never answered is declined at once as before.

### Restart debounce (`SC/🧮️closure`, `SC/🟦️.ts`, schema)
- `editRate` (scheduler and cache only): quiet = `gapFactor` (3) times the mean gap of the last 8 edits of the last hour, between the base (120 s, 300 s) and 30 min; maximum deferral = 4 times that, at most 2 h. One edit keeps the base, a burst coalesces into one hand-over (`sidecarRestartRatedV1`, pure, `createSidecarRestartDebounceV1`).
- `scope.inert` (scheduler and cache): `/🛰️sidecar/🚦️ready/` and `/🛰️sidecar/🤝️ready-drain/` are excluded from the closure watch (`createSidecarClosureWatchV1` `exclude`), so no edit of the readiness role restarts either sidecar. The real closure of both holds no file of it (test).
- `verify` (scheduler, cache, agent): before a due restart `sidecarCodeLoadsV1` bundles the entry module (`bun build --target=bun`, nothing run: syntax, every import and every named export resolved), keeps the old code serving and says once per version (`waitingForLoadable`, EN and DE) while the new code does not load; the restart follows the next edit that loads. A timed-out check proves nothing and lets the restart go on. Type errors are not a reason to wait: the runtime does not check types, and a successor that cannot start never replaces its predecessor anyway (`handoverFailed`).

## 3. Tests

| Test (new) | Vectors | Oracle | Result |
|---|---|---|---|
| `SC/🧪️tests/⏲️rate/` rate-stretched debounce | `🔣️.json` 7 cases with hand-written restart times | `🐍️.py` replay model | 3 pass |
| `SC/🧪️tests/🔬️load-gate/` load check, gate and inert closure | `🔣️.json` 5 cases | TypeScript compiler diagnostics (third party) | 9 pass |
| `SCH/🧪️tests/🤝️handoff/` final table | names and rows | `🐍️.py` names the file and reads it without scheduler code | 3 pass |
| `SCH/🧪️tests/🧊️hold-only-the-worker/` placement after a hand-over | 3 scenarios | `🐍️.py` model | 2 pass |
| `RE/🚀️offload/🧪️tests/cache-restart-patience` | 6 cases | `cache-restart-patience.py` | 2 pass |
| `RC/🖥️server/🧪️tests/🤝️index-before-listen/` | event order per scan mode | in the vector | 2 pass |

Changed: `SCH/🧪️tests/🟦️.ts` (the hold test now says that another machine takes work at once). Existing suites run: `🎯️scope` (33 of 34; the failing one builds the closure of the cache and exceeds 5 s on this load), `🔁️restart` 26 pass, `🤝️handover` 4 pass, `🛟️handover-failed` 1, `🧮️closure` 6 of 7, `SCH/🧪️tests/🟦️.ts` 37 of 38, `cache-health-retry` 7 pass.

Failing before and not touched by this work: `🌗️foreign-wait` (expects the agent to have the scheduler's foreign wait, the schema gives it 5 min), `🧮️closure` real agent copy (another agent's `💻️client/🔌️mcp/📥️installation` reads a schema file by URL that the copied closure lacks), `SC/🧪️tests/🟦️.ts` two real-process tests (agent does not join within the budget under a load of 45), `SCH` "a restarted worker of one origin replaces the registration" and `cache-health.test` "named operation reports HTTP 503" (the second one counts probes and predates the 503 retry of the previous ticket).

## 4. Live verification (cold `repo cargo --store=shared --configuration=prototype -- check` of the puzzle engine, fresh `--target-dir` in `🗑️generated/handover/target`, unique `--config build.rustflags=["--cfg","semio_cold_handover_<n>"]`, lane `p55b18`, started 01:10 UTC)

Hand-overs triggered by real edits of the sidecars' own code while the run was in flight (each is a launcher hand-over with a successor, no daemon restart):

| Time (UTC) | Sidecar | Code in the successor | Window | Receipts of all lanes (offload attempts) |
|---|---|---|---|---|
| 01:03:44 | scheduler | handoff, no fix of the hold | 01:03:14 to 01:05:14 | 42 `offload-run`, 1 unit deadline, 0 `offer preparation`, 0 503, 0 queue-timeout |
| 01:14:44 | scheduler | handoff, no fix of the hold | 01:14:40 to 01:16:00 | 14 `offload-run`, **21 `queue-timeout`** (placement frozen 60 s), 5 `16 Unauthorized` and 4 `Content store answered 401` in the first 2 s |
| 01:20:44 | scheduler | handoff and hold fix | 01:20:40 to 01:22:00 | 14 `offload-run`, 8 retried `worker-restart` (re-offered, done), **2** queue-timeout, 0 infrastructure fallback; successor `cancelled 7` in its first minute (was 30), `queue wait max 1 ms over 21 assignments` (was 16 287 ms over 92), both returning-without-task operations requeued within 2 s |
| 01:00:18 to 01:01:07 | cache | index read before listening | 01:00:10 to 01:01:30 | 33 `offload-run`, 0 `offer preparation`, 0 503 |
| 01:15:21 to 01:15:36 | cache | index read before listening | 01:15:15 to 01:15:50 | 0 cache related fallbacks (the 11 queue-timeouts are the scheduler freeze of 01:14:44) |
| baseline 00:44:50 | cache | old code (daemon-driven cold restart) | 00:44:50 to 00:46:20 | **10 `offer preparation`**, 1 `Content store answered 503`, 3 unit deadlines |

Reading of the table, honestly:
- Scheduler: no action was cancelled by a hand-over. Every hand-over restored the whole table (journal plus final table: `restored 5` + `handoff 1`, 0 of 1, 0 of 6) and the workers resumed their tasks (`resumed 5 of 6`, `4 of 6`). What did hurt was the 60 s freeze of the placement in the hand-over of 01:14:44 (21 requesters compiled here); with the fix the same hand-over (01:20:44) cost 2 queue-timeouts and no other fallback, and the operations whose worker came back without them were requeued within 2 s. The `cancelled` counter of the successor in its first minute is now 7 (was 30 and, a day earlier, 24), all of them requesters that left on their own.
- Cache: with the index read before listening, the two hand-overs of the session cost no 503 and no `offer preparation` in the first minute (baseline of the old behaviour: 10 offer timeouts and a 503 in 90 s). One cluster remains 1 to 2 minutes after the second hand-over (01:17: 9 `offer preparation`, 2 health 503) while the successor ran `cache gc --reclaim 30 GiB` (01:16:49); further clusters at 01:33, 01:39, 01:43 and 01:44 have no hand-over near them, and the health probe of 01:19 to 01:33 shows the cache answering in 1 to 5 s or not at all on a host at load 45 to 60. These are the stalls of the retirement passes (previous ticket, follow-up 1), not the restart.
- Whole cold run so far (lane p55b18, 01:10 to 01:51, 1075 units seen, run not finished at the time of writing; exit code in `🗑️generated/handover/check.exit`): 550 offloaded of about 660 attempts (83 %); fallbacks: 39 `Content store answered 507 (memo)` (disk reserve), 17 `offer preparation`, 16 unit deadlines of 30 s, 15 queue-timeouts (11 at the 01:14:44 freeze, 2 after the fix, 4 `connect` at 01:19), 1 `16 Unauthorized`, 2 `401`.
- The cache hand-over could not be repeated on demand (open item 2); the scheduler one was measured three times.

## 5. Delivery

Promoted with `SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en` (`lossless-promote.sh`, exit 0 at the first try, `🗑️generated/handover/promote.status`); the live sidecars restarted themselves by hand-over onto the new code (scheduler 00:50:43, cache 01:00:18). No Rust change.

## 6. Open

1. The 401 burst at 01:14:44 (5 gRPC `Unauthorized`, 4 cache 401, all within 2 s of the successor start): both verifiers read the fleet registry that the successor's `syncFleetIdentityV1` rewrites at its start; not seen at 01:03:44 and 01:20:44. A write-then-rename of the registry files or one retry of a 401 on a signature the registry has just been refreshed for would close it.
2. A hand-over of the cache under the cold run could not be forced: other agents edit `🌐️remote-cache`, `🗄️cas` and `🧺️fleet-collect` all the time, which keeps the quiet period of the cache open (the new rate stretch makes it longer, by design); the cache numbers above are the two hand-overs that happened with the new code, plus the baseline.
3. The cache is at its high watermark (73 to 88 GiB free against the 74.11 GiB reserve): `Content store answered 507 (memo)` is still the largest remaining fallback class (45 of the last hour) and has nothing to do with restarts.
4. Promotion: the first promotion (00:57, exit 0) carries the cache and scheduler hand-over code; the later ones (hold fix and the type fixes) were blocked by the candidate load check `repo leases status ended with status 1` of the live tree at 01:43 to 01:47 (a file of another agent; `repo leases status` of the live tree runs), while another agent promoted the snapshot 7b04b6da4ce6 at 01:22 UTC that already holds the hold fix. `repo typecheck --no-importers` of the 13 touched source and test files: exit 0 (`🗑️generated/handover/typecheck-3.log`).
