# CS1 (12/07): why the fleet cache server refuses 2,300 to 6,700 requests a minute, and the stages that fix it

Stages under `/Users/ueli/semio-wave-sp/1207/CS1/{a,b,c,rx2a,rx2b,rx2d,rx2e}`; proof stages `a0 b0 rx2b0 pc0 pc pe0 pe` (red = tests only, green = merged); proof logs were in `T/🗑️generated/CS1` (deleted at the end). The earlier CS1 (12/05, the cas gc) is kept at the end of this file.

## 1. What the live server does (measured 01:00 to 02:30 CET)

| fact | evidence |
|---|---|
| The 503 storm is over since 00:36:19 (last `refused` line). 237,812 refusals in that process, 72 window lines 23:21 to 00:36. | `build-cache.log`, `grep refused` |
| Since 00:48 the launcher ends the cache child every 2 to 3 minutes: 103 `cache handover: the index read stood at N entries for 122-135 s` lines in total (96 at 01:00), every restart is 35 s without a listener (start 00:56:59, `serving` 00:57:34) and loses the scan. | log; `lsof` shows no listener between a kill and `serving` |
| Why: the child only counts `scan` and `ready` events as progress (`🛰️sidecar/🗄️cache` `progressed`). After the snapshot-fed scan (finishes in about 10 s) the collection runs without any of them: `memory-facts.json` phases at load 46: `judge` 1.0-1.3 s, `dangling` 1.5-2.0 s, **`blobBound` 60.6, 78.6, 79.6 s**, **`pins` 13-28 s**, then persist and snapshot write. 130 s without a tick against the 120 s stall window of `🩺️listener-watch`: the child is killed at the moment it would announce `ready`, so no index read ever finishes and the next start repeats it. At load 11 (02:25) the same process finishes inside the window and stays up (serving since 01:15:32 = 10 min). The 175 MB `index.snapshot.jsonl` is rewritten only after a completed collection (or on the 5 s close), orphaned `.tmp` files of killed writes (101 MB 12/06 21:18, 146 MB 22:44) sit in `v1/.retention`. | `sample` of the child: main thread idle in kevent (1189 of 1852 samples), no store file open; phases from `memory-facts.json`; store code `refresh()` = scan, collect, saveSnapshot, only then `ready` |
| The same rule can end a healthy serving child during a maintenance pass: after `ready` a later `scan` message sets `done:false` again and the pass (collect 80+ s) goes silent. 23:21 to 00:36: the last message was such a `scan`, the launcher fired only at 00:36:19 ("stood for 4513 s"); why the 15 s watch did not fire for 75 minutes is NOT determined (it never judges while a successor is awaited or the launcher was stopped by the host warden; no log line explains it). | log 23:18-00:37 |

## 2. What the roughly 614 in-flight requests were (root cause of the storm)

The process that produced the storm is gone (restarted at 00:36:19), so this part is inferred from code and the log, not sampled:
- The ceiling is 614 (`fileBudget / 4`). 175 connections cannot hold 614 slots at once (HTTP/1.1, one request per connection): the surplus are handlers whose client already left, or long polls.
- The only request kind that holds a slot for seconds without doing work is the claim long poll `GET .../claim/<kind>/<key>/await`, up to 25 s (`maximumAwaitMilliseconds`), up to 4096 waiters, counted against the same ceiling and the peer share. It also changes no counter: `counters.json` is rewritten only when a count changed, and a hit/miss/put never completed, so "frozen since 00:23" means zero served cache operations, not a stuck timer (the ledger flushes every 5 s again: updatedMs 02:10:13, 550 restarts).
- The claim await ignored the client: the table kept the waiter for the whole timeout after the request ended (`request.signal` was never read). Clients that time out earlier and retry piled up abandoned waiters.
- Every slot was therefore held by waiting, not working: no read or write got through (counters frozen), the queue (2 s) expired, 2,300 to 6,700 refusals a minute. The event loop stalls in the log (1.7 to 12.9 s, 130 to 404 open files) made clients time out and retry.
- Who: the server had no per-address count. Right now (quiet) `lsof` shows .70 (this host, the scheduler sidecar pid 30028 holds 48 keep-alive sockets, no loop), .80 5, .91 2. At the storm: about 143 of 175 from two worker addresses (.81 80, .163 63, from UC1's lsof). I did NOT touch any client: no local client is in a loop (scheduler sidecar, steady 48 sockets; no `fleet-upload` process) and the other machines are off limits. The log line now carries `most from: <ip> x n` after RX2b + CS1c, so the next storm names its machines.

Not found: a retry loop without backoff in the nx front on 503 of an await (loop re-claims first and a refused claim returns `unavailable`), so no hot loop there; the content client (RX2a) is the one without a shared pause.

## 3. The RX2 stages: which address the cause, and the rebase

| stage | addresses | deps before | real dependency | action |
|---|---|---|---|---|
| RX2a client pressure (shared pause, AIMD, classes, resumable scan) | the flooding client behaviour (RX2 measured 97 % refused requests without it) | RC1c,FS2e,CB1c,OPS2b | **file chain only**: its 4 hunks on the content client sat on top of RC1c/OPS2b; the same 5 edits apply to live textually (import, option type, `transport` const, one fetch call, `missing:` wrapper), the pressure and scan modules are new files | rebased on live, no deps (`1207/CS1/rx2a`) |
| RX2b server class share + `most from` log | attribution and fairness | RC1a,RX2a | RC1a already in live (admission dir, 25 % peer share); RX2a only through ONE test line (header name constant) | rebased, that assertion is the literal header, no deps (`1207/CS1/rx2b`, clean against live bases) |
| RX2c upload deadline | gate upload phase, not the storm | FQ2c2,FO1e,FQ1b2,FV2b3 | **semantic**: `checkoutTestUploadMillisecondsV1` is not in live (FO1e/FQ1b2) | left in place (queue line 29) |
| RX2d class header on the sealed exchange | needed so the admission sees the class of sealed requests | RX2a,CB2b,RC1e,RC1g,RC1m | file chain (stage base had the streaming sealed client of RC1e); live sealed client has the 2-line spot | re-expressed on live (`1207/CS1/rx2d`) |
| RX2e server reads the class | wires RX2b | 11 deps | only RX2b + the server file | re-expressed on CS1c's server file (`1207/CS1/rx2e`, after RX2b, CS1c) |

## 4. New stages
- **CS1a** (`a`, root cause 1): the launcher counts every `work` event as progress. New pure `sidecarProgressSignalV1` (listener-watch, schema `Progress` policy `scan, work, ready`, throttle 1 s) used by the cache child; the store announces `work` on every real yield of its slicer and at start and end of every phase; once `ready` was sent every later message stays `done`. Tests: Python oracle (9 vectors, `cases.json` `progress` + `🐍️.py progress`), a 500 s simulation (300 s of work never judged stalled, first silent 120 s after it is), store test on 150,000 entries: work events equal the slicer's measured yields, two events per phase. Red: `a0` (SyntaxError: export `sidecarProgressSignalV1` missing).
- **CS1b** (`b`): a claim long poll ends and frees its waiter when its request ends (`table.await(..., signal)`, route passes `request.signal`; waiter bookkeeping once). Tests: table and route level (waiting count 1 to 0, pre-aborted signal, normal wake unaffected). Red `b0`.
- **CS1c** (`c`, after RX2b): claim awaits get their own lane (`🖥️server/⏳️await-lane`, schema first, en/de text, Python oracle 6+8+3 vectors): at most 50 % of the ceiling (min 8) wait at once, they never count against the ceiling, peer share or queue, the one above is refused at once with 503 and `retry-after: 2`; refusal kind `await`; the entry passes the peer to the refusal log (`most from:`). Integration test on a real server with ceiling 2: 8 long polls wait, a read is answered 404 at once, the 9th wait is 503. Red `pc0`, green `pc`.

## 5. Not done / follow-ups
- Unit-cache fleet client (`🛰️fleet/📡️client`) has its own breaker and no shared pause: wrap its fetch in `pressureFetchV1` with `priority:"background"` once RX2a lands (separate process per cargo wrapper, so the gain is smaller than for the long-lived content client). No Rust client twin exists in the tree for the content protocol (only the TS clients speak it).
- Counter flush on its own timer: already is one (5 s, only when a count changed); nothing to change. `retry-after` is honoured by the content client (RX2a) and capped; the server-side retry-after is jittered 1-2 s (RC1a).
- Interim for the flapping before CS1a lands: the launcher reads `SEMIO_SIDECAR_LISTENER_STALL_MILLISECONDS` (default 120000); starting the cache launcher with 600000 stops the loop. NOT done (needs a restart of the service; the process is serving right now at load 11).
- blobBound is 60-80 s of sliced CPU per pass at 272k entries (the sync plan function itself is 0.57 s for 272k rows, measured): a heavy but yielding phase; making the per-row `entryRefIds`/`blobSize` awaits cheaper would shorten every maintenance pass. Not staged.


---

## Earlier CS1 (12/05, gc of the cas)

ready to land: CS1 (1 stage, 6 files + 1 new test, precheck OK, queued); the 10 GiB of stale cas/l overlays are already deleted (10:49, 12/05)

# CS1: where did the gc's 35.84 GiB go

## Answers
1. **Root walked**: the right one. `v1/o` of `~/.cache/semio/cas` = volume disk48s1 (83 GiB). 132,599 scanned entries match the 138,205 files there now. No other store is involved.
2. **Clones**: no. Logical size of the 138,205 objects is 61.6 GiB; volume used 73 GiB = 62 GiB objects + 10 GiB `l` + small; no link count above 1 in `o`. Unlinks released real blocks.
3. **Refill**: yes. The gc ran about 08:10 to 09:20 (not 09:50; the log mtime is 09:20, the 09:50 figure is the guard row at 09:52). Birth times (stat %B) of the files in `o` now: 88,671 objects / 41.8 GiB were born after 08:10, in 10-minute buckets 08:30 to 09:20 (5, 10, 3, 11, 11 GiB). Samples are cargo rlib archives (`!<arch>`): unit-cache writes of the fleet builds, written as fast as the gc unlinked. Only 146 were born after 09:20 and 137 after 09:25. So 36 GiB out, 42 GiB in: net zero, free space stayed 10.1 GiB (guard rows: free 10,060 MiB at 07:11, 10,084 at 08:20, 10,140 at 09:52). The store grows until the hard reserve (10.6 GB, "the store never grows into it"), so free space on this volume sits at the reserve whenever the store is at its cap. Since 09:52 the role file `v1/r/cache-host.json` exists and the cap is 60 GiB (guard row 10:12: cap 64,424,509,440, used 66.1 GB measured); 60 GiB + 10.6 GB reserve leaves about 12 GiB for everything else on an 83 GiB volume, which is less than the 16 GiB `repo stage cargo` needs whenever the store is at cap. That is a policy decision (cache-host role floor 72 GiB clipped by the budget cap), not staged here.
4. **Accounting**: `freedBytes` is the logical size of the unlinked files; the per-file unlink is real (no clone sharing found) but the number says nothing about what the volume gained when writers refill meanwhile, or when blocks are shared. The census written at the end (61,354 objects, 26.9 GB) also ignores what was stored during the run; `usage.json` measured 66.1 GB at 10:10. Fixed in the stage (below).

## The l directories (10 GiB, 11/30)
- Owner in code: the source snapshot (`build/📸️snapshot`): `snapshotBaseV1` puts `<overlay parent>/<hash of the live root>/s/<lane>` (+ `<lane>.manifest.json`) below `landOverlayBaseV1`, which is `<store root>/l` when the process was started with `SEMIO_LAND_VOLUME`. 3f08 and e0d1 were 5.1 GiB lane snapshots (`s/main/🧰️framework`, manifest `open:true`, `entries:{}`); 4e4f and 6e97 were empty `s` folders.
- Never retired: `snapshotPruneOrphansV1` only runs at the end of a snapshot run on the same parent (line 860), `snapshotRetireBaseV1` only on land overlay disposal; the disk writers `land-overlays` and `land-overlays-cas` skip the name `s` (`remoteCleanProtectedNameV1`), so nothing ever retired them once the volume pin stopped being used.
- Proof of no use (10:18): `mount` and `hdiutil info` list nothing under cas/l; `lsof +D` on each of the four directories empty; the only running batch, B094316 (pid 12097, START 09:43, no END), runs with `SEMIO_LAND_CACHE=/Users/ueli/.l-H403`, no `SEMIO_LAND_VOLUME`, no open file under cas/l; no train.log line names them; newest mtime in the tree 11/30 15:53.
- Deleted one directory at a time by literal path: 4e4f, 6e97, e0d1, 3f08. `cas/l` is now empty.

## Measurements (df -k of /Users/ueli/.cache/semio/cas)
| moment | avail |
|---|---|
| before (10:18) | 10,368,800 KiB (9.9 GiB) |
| after 4e4f + 6e97 | 10,368,796 KiB |
| after e0d1 | 15,430,408 KiB (14.7 GiB), +4.8 GiB |
| after 3f08 | 20,571,692 KiB (19.6 GiB), +5.0 GiB, total +9.7 GiB |
| 10:34 (refill) | 16,428,836 KiB (15.7 GiB): 10,485 new objects since 10:20, writers resumed |
`repo cache cas status --json` at 10:25: free 20.7 GB, role cache-host, used fraction 0.766. Free space will drift back toward the reserve while the store is below its 60 GiB cap and builds write; run `repo stage cargo` soon or lower the cache-host cap.

## Stage (/Users/ueli/semio-wave-sp/1204/CS1/a, queued as `CS1 /Users/ueli/semio-wave-sp/1204/CS1/a`, no `after`)
- `🗄️cas/🧹️collector/🟦️.ts`: `collectCasV1` now wraps the unchanged collector, measures every distinct volume (store root and declared areas, keyed by device) with `readFreeSpaceV1` (statfs) before and after, and returns `volumes:[{directory,device,freeBeforeBytes,freeAfterBytes,freeDeltaBytes}]` (signed, so a refill shows as a negative or small delta); no volumes for a dry run or a locked result; the formatter appends the measured line to the unreferenced and the full report. `freedBytes` stays the logical size.
- `🗄️cas/🧬️schema/🔣️.json`: message `volumeRelease` en and de.
- `📸️snapshot/🟦️.ts`: `snapshotPruneOrphansV1` takes `{dryRun,measure}` and returns `{name,bytes}` rows (no callers beyond the test and the run end).
- `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts`: `land-overlays` and `land-overlays-cas` retire orphaned snapshot folders first, bytes counted in the writer's freed total (dry run counts only), so `repo cache gc` and the disk gate reclaim them.
- Tests: new case in `🗄️cas/🧪️tests/🟦️.ts` (injected statfs rows, signed delta, en/de text, dry run, default reader vs Python `os.statvfs` within 512 MiB), extended `📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts`, new `🧹️disk-recovery/🧪️tests/🗺️land-snapshots/🟦️.ts` (bytes equal Python `st_blocks*512` walk; live root kept; dry run removes nothing).
- Red then green: writer test red (Expected 81920, Received 0) on the base writer; cas test red on the base collector; green on the stage. Direct bun with `--timeout 120000` and the pinned Python, nice 15: orphans + land-snapshots 2 pass; cas test file + partition tests 78 pass; one load flake ("a fresh guard reuses a recent matching automatic over-cap collection", spawns a child) failed once in the full file and passes alone twice, also on the base collector.
- Stage-restricted tsc over the six files: no error in the touched files after fixing the test's `collect!({needBytes:0,signal})`; the 35 remaining errors are in other modules (unresolved `@semio-tech/*` from the overlay) and the same with or without the stage.
- Precheck: `CS1 OK` (title 194 chars). Overlay: a private APFS clone of 🧰️framework in ~/.l-CS1 (realpath checked, no live file written, live bases re-hashed equal to the stage bases), deleted at the end; no mount was ever made.

## Not done
- No change to the cache-host cap or the reserve (policy). No store rewrite of the census (it is recomputed by the next full scan).

---

# CS1 final status (12/07 13:30, supersedes the stage ids above: CS1a/b/c/d are now CS2a/b/c/d)

## Stages, proofs and queue positions (all precheck OK)
| Queue id | Stage dir (under /Users/ueli/semio-wave-sp/1207/CS1) | What | Red | Green | Queue |
|---|---|---|---|---|---|
| CS2a | a | cache child `work` events count as progress for the launcher (stops the 120 s kill flapping) | a0 red (missing export) | listener-watch test 105 s + responsive store test | line 2 (right after WD3a, put there by head.py) |
| RX2b | rx2b | admission background share + refusal log "most from" (rebased on live, no deps) | rx2b0 4 fails | 297 s pass | line 3 |
| CS2c | c (after RX2b) | await lane (claim long poll cap 50 % of the ceiling) and peer attribution in the refusals log | pc0 red | pc 179 s pass | line 4 |
| RX2e | rx2e (after RX2b, CS2c) | server reads x-semio-priority and passes it to admission | rx2e0 red | 192.7 s pass | line 5 |
| RX2d | rx2d (no deps) | sealed client forwards the priority header; test literal instead of the RX2a module import | rx2d0 red (527 s) | 201.3 s pass, typecheck passed | line 6 |
| CS2b | b | claim long poll is abort-aware (table and route), waiting by condition instead of fixed sleeps | b0 2 fails at 20 s | 195.6 s pass, typecheck OK | after RX2d |
| CS2d | d | `ensureCacheAreaHomeV1`: image attached but volume not mounted, or mounted at another path, is mounted at its place; the cache launcher (remote-cache command), worker, agent sidecar and bootstrap use it | d0 red (module missing) | 522.9 s and 15 s re-run pass, typecheck of module + 4 callers passed | after CS2b |

Left as queued, not replaced: RX2a (its test file uses `busyBudgetMilliseconds`, absent from live: a real semantic dependency on RC1c/FS2e/CB1c/OPS2b; my rebased copy failed its crowd test with 503s and 5 type errors), RX2c (needs `checkoutTestUploadMillisecondsV1`). The old RX2b/RX2d/RX2e queue lines were replaced by the stages above.
Known and not mine: typecheck of the RX2e stage lists 2 errors in two unrelated test files (caching/bootstrap/fleet-fetch install tests, tools/semio tests); RX2a's typecheck errors are in its own tests.

## Operations on this host (all logged in coordination.md)
- 02:40 killed cache child 9829 + launcher 23569 (both blocked in one rename() syscall, zombie unreaped); 03:11 killed scheduler child 30028 (blocked in openat, connection reset); later removed my own duplicate launchers; mounted the unmounted cache volume (`diskutil mount -mountPoint .cache/b/p/m disk15s1`).
- Neither the restarts at 01:15 / 02:15 nor 02:36 were mine; they were the launcher's own 120 s no-progress handover (CS2a).

## Cause of the unmounted cache volume (.cache/b/p/m), honest status
Not proven. Facts: the image (disk14/disk15) stayed attached, volume disk15s1 "Mounted: No", while all other images stayed mounted; the launcher then logged "The partition products is not attached" in a loop. The only unmount activity in the unified log is the hourly HH:15 image kick (apfs addVolume/mount/unmount/deleteVolume of the sibling volume `semio-trim`, by device id found by name; it refuses a container not owned by the image). By code it cannot unmount the main volume, but the forced unmounts (options 0x1) and the container re-read when a volume appears/disappears cannot be excluded, and diskarbitrationd redacts disk ids. fseventsd collapse and jetsam of diskimagesd: no evidence found (fseventsd was at 7.8 GB / 100 % CPU, swap 13 of 14 GB, which made every open/rename of cold processes stall). Next evidence: `log stream` for diskarbitrationd over one HH:15 with the volume list before and after. CS2d heals the effect either way. Name check: `repo verify` does not exist; `🩹️remount` conflicts with no registry rule I found; if land refuses, rename to `🔌️remount`.

## Root cause summary (unchanged)
(1) launcher kills the healthy cache child about every 2.5 min (CS2a); (2) claim long polls plus abandoned handlers hold all 614 admission slots (CS2b, CS2c, RX2b/e); host thrash (swap, fseventsd) turned every restart into a long stall.
