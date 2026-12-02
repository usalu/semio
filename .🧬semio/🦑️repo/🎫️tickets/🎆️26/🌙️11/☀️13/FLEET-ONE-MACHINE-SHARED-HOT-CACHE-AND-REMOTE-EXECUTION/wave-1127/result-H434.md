ready to land: /Users/ueli/semio-wave-sp/1201/H434/stage (gate check pending, train checks; 11 bases current at 13:2x 12/01 + 9 new files; lands independently of H400/H414/H433 (already live), land any time; after landing the cache role restarts itself by handover as for any own-code edit)

# H434: fleet cache server RSS growth, SIGTERM ignored, self-guard (12/01 12:54-13:25)

## 1. Measured now (new instance after the SIGKILL at 12:54)
Sampled with `ps -o rss=` every 60 s (raw: `T/🗑️generated/H434/rss.txt`, `rss2.txt`; host 32 GiB, load 25-59, swap 7.6 of 9 GiB used):

| time | RSS GiB | what the log says |
|---|---|---|
| 12:54 (pid 49597, 40 s old) | 1.19 | reading the index (44 k entries) |
| 12:56 | 1.88 | index 107-180 k entries |
| 12:58-13:04 | 1.95-2.14 | index read (402 555 entries at 12:02Z), collection after it |
| 13:05 / 13:06 | 1.44 / 1.12 | GC |
| 13:07 / 13:08 | 2.53 / 2.83 | peak with nothing logged: a collection pass (pins, judging, status) allocating |
| 13:09 / 13:10 | 1.21 / 0.83 | GC; at 13:08Z the closure watch had started a handover (code change in `⚡️caching/.../pool`), successor pid 80953 listens 13:10, old drains |
| 13:15-13:18 (pid 80953) | 1.16, 1.04, 0.85, 0.94 | |

So a fresh process saws between 0.8 and 2.8 GiB within minutes; the live data is about 1 GiB (402 k index rows + 305 k sidecar slots, measured: ac files 398 878, `.meta` 305 073 with 3.8 refs each, provenance journal 680 k lines kept to 500 k rows, 271 MB fleet dir). Growth to 6 GiB in 4.5 h is not reproducible in 15 min; what I could attribute from the log and the code is below. Peaks are what the allocator keeps (JSC does not give the freed pages back for minutes; under swap that is the whole story of 6 -> 8.3 GB).

Activity (log `.cache/f/sidecars/build-cache.log`, counters `v1/counters.json`, no per-request log exists: `onRequest` events are dropped by the sidecar):
- cumulative since 11/25 (247 restarts): cas hits 45.6 M, cas puts 8.7 M, ac hits 5.3 M, ac misses 7.8 M (1.17 M stale), cas rejected 1.96 M; roughly 100 requests/s on average.
- 503 "busy" (concurrency ceiling = fd budget / 4 reached): 64 005 refusals in the 3.5 h of the old instance, bursts of 3 000-4 700 in 60-70 s. A refused PUT never reads its body.
- stalls (>= 1.5 s) top frames: `countEventV1` appendFileSync (sync append per cache hit; 237 of the attributed stalls), JSON `parse`, `pinCandidates`, `retentionStatus`, `judgeStalenessV1`.
- periodic refresh (`maintenanceSeconds` 300): the whole directory again, 399 k `stat` + 305 k sidecar reads and parses per round, a second index and slot map next to the live one while it runs; and the sealed route (every in-group fleet request: `inGroup` = sealed) holds, per request of N bytes, the ciphertext, the decrypted body, the inner `Request` body, the reply and its sealed copy (about 5 N) with N up to `maximumEntryBytes` = 1.25 GiB and up to 64+ requests in flight.

## 2. Root causes found (code) and what the stage changes
1. Sealed exchanges were unbounded in memory (5 copies of up to 1.25 GiB each, no budget). New `🧠️memory`: a buffer budget derived from host memory (2 % of the host, floor 64 MiB; an exchange reserves 5x its size; the only exchange in flight is always admitted so a large blob is never refused for ever). `createSealedHandlerV1` takes `budget`/`busy`: an exchange that does not fit is answered 503 `retry-after: 1` (bilingual text, counted as `busy` refusal), request and reply are both reserved before they are read; `createSealedFetchV1` now keeps a 503 and its `retry-after` instead of turning it into 502.
2. Periodic refresh rebuilt everything (400 k stats + 305 k JSON parses + two full maps, every 5 min). `scan(requested, incremental)`: after the first full scan the refresh only lists the names, drops what is gone, reads what is new and reuses the rows and sidecars the process holds (`known` hook in `scanRemoteCacheDirectoryV1` / `scanRemoteCacheMetaV1`); a full scan again every hour (`fullScanMilliseconds`). In place update, no `clear()`/rebuild of 400 k rows.
3. `blobSizes` (hash -> size) never shrank: now at most 262 144 rows, oldest quarter leaves.
4. Peer read-through and the peer exchange buffered up to 1.25 GiB per answer: bounded to `peerBufferBytes` 128 MiB (413 above).
5. SIGTERM: the in-process bound was a timer on the main thread (30 s) = the same instant the coordinator killed, and it cannot fire while the thread is held (swap, GC of an 8 GB heap, sync stretch). New `🪓️deadline`: a thread started with the process; on abort the main thread arms it (`shutdown + 5 s`) and the thread ends the process with SIGKILL. Cache shutdown bound 30 s -> 12 s (`Restart.cache.shutdownMilliseconds`, also used by the launcher's `end`), `stopGraceSeconds` 10 -> 4, `closeSeconds` 5 -> 3 (the stop sequence is now 7 s worst case). Nothing raised.
6. Self-guard (item 3 of the brief), `🧠️memory`: bounds from host memory: soft = max(1 GiB, 14 % host) (4.5 GiB on 32 GiB), hard = min(12 GiB, max(20 % host, soft)) (6.4 GiB), samples every 5 s, 2 consecutive samples above a bound act once. A sample above soft first asks the runtime to collect (`Bun.gc(true)`, at most once per 6 samples) and measures again, so heap that only waited for its GC never restarts the process. Soft: `context.restart()` = the same handover as a code change (successor binds the port, then the old process drains). Hard: `context.leave()` = drain and exit 75, the launcher starts a fresh child at once. Each decision is a typed record `RemoteCacheMemoryRecordV1` (stage, rss, bounds, host, time, `text.en`/`text.de`), logged bilingual and written to `<index>/v1/memory.json`.

## 3. Tests (all ran on a clone overlay on the coordinator, `nice -n 10`, load 45-59)
- `🧠️memory/🧪️tests`: 8 pass, including the Python oracle (`🐍️.py`) on 400 seeded hosts (bounds) and 150 seeded sample runs (guard stages), the incident numbers (8.3 GB above hard, 2.2 GB below soft on 32 GiB), clamps, spike vs confirmed, reclaim, typed bilingual record with the injected clock, real timer, buffer budget.
- `🔐️sealed/🧪️tests`: 7 pass (new: a second exchange that does not fit while one is in flight gets 503 + retry-after through the real fetch, budget back to 0).
- `💾️store/🧪️tests/🔄️incremental` (new) 3 pass: removed entry forgotten, written one learnt, unreadable sidecar of a held entry NOT re-read by the incremental refresh and dropped by the full scan, nothing put during the run is lost. Other store tests 17 pass (responsive, pin-ceiling, consistency, handover, orphans).
- `🪓️deadline/🧪️tests` (new) 2 pass: a child held in `for(;;){}` after arming is ended by SIGKILL from the thread; unarmed leaves the process alone.
- Server tests (8 files): 51 pass / 3 fail / 1 error on the stage overlay and the same 51/3/1 on a live-only overlay (red on live: oracle `.py` of action-result not in my overlay, 507 admission test, heads fixture dir), so none is caused by the stage.
- Sidecar tests shutdown/scope/handover-failed/handover: 29 pass. restart + main (`🧪️tests/🟦️.ts`), stage overlay: 32 pass / 2 fail / 1 error; live-only overlay: 31 pass / 3 fail / 1 error. The two real-process tests that fail on both (scheduler role 187 s, agent lease) time out on the loaded coordinator; the third live failure (cache role test) passes on the stage run.
- Typecheck: `tsc --noEmit` over the 14 touched files and their tests with the repo tsconfig options, in the overlay: zero errors in `🌐️remote-cache` / `🌐️remote-execution` (13 unrelated lines of overlay noise: missing workspace packages and `.cjs` declarations not in the overlay). The land gate's own typecheck did not run (no `repo land check`, addendum 02:15): the train checks.

## 4. Never ran / open
- Not run: the real cache sidecar with the stage (no way to start a second server on the group port here), `repo land check`, other platforms. The `context.restart/leave` wiring in `🛰️sidecar/🟦️.ts` and `🗄️cache/🟦️.ts` is covered by typecheck and by the guard test, not by an end-to-end process.
- Not reproduced: the 6 GiB at 4.5 h itself. After landing, verify: `ps -o rss=` of the cache child stays under 3 GiB over 4 h, `v1/memory.json` absent (or a `soft` record with the numbers), and no "refused ... busy" bursts above the old 3 000/min.
- Still open (H400 list): sync `countEventV1` append per hit, `judgeStalenessV1` without slices, 1 076 library files in the cache closure, provenance rows (500 k x ~400 B), chunked sealing (a 1.25 GiB sealed upload still needs ~5x that for its one exchange; the budget only keeps a second exchange out).
- Stopgap on the box until it lands: none needed, the current instance sits at 0.9-2.8 GiB.

Land order: any; touches `store`, `server`, `sealed`, `collector`, `retention`, sidecar module/cache role/shared/schema and `🔣️policy.json` (responsiveness numbers only), so land before other stages touching those files or restage (bases are live hashes of 13:2x).
