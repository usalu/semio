ready to land: RC1a, RC1b, RC1c (queued, precheck OK) and RC1d (index snapshot + pin inheritance) and RC1e (streamed sealed uploads) (queued, precheck OK; RC1e chained after CB2b, whose lease change it carries)

# RC1: remote-cache 503 storm, memory accounting, undercounted refusals (12/06 03:00-04:30)

Stage root `/Users/ueli/semio-wave-sp/1206/RC1/{a,b,c}`; proof overlay `.../RC1/proof/live` (APFS clone of live + stage); scripts and load repro `T/🧰️scripts/RC1/`. Lane OPS1 (CAS space, 507) was not duplicated.

## 1. Dedupe
H434 (landed 12/01, `result-H434.md`) added the sealed buffer budget, the incremental scan and the heap governor. It did not add admission, it measured the heap and it left the early-refusal body unread. Nothing else touches `🖥️server/🚦️admission` (new), `client-counters` classification or the footprint. Queue grep: no queued stage touches the files of RC1a/RC1b; FS2e and CB1b touch `🗄️content` (RC1c).

## 2. Root causes (evidence)

### 2.1 The 503 storm (9.9 M in 9 h, 770/s at the worst)
1. **The ceiling is flat and refuses instantly.** `maximumConcurrentRequests = max(16, fileBudget/4)`; live: `kern.maxfiles` 245 760 / 100 = 2 457 descriptors / 4 = **614 requests** (`lsof` of the listener pid: 674 descriptors, 574 sockets). Above it every request got an immediate 503 with a fixed `retry-after: 1`, so a refused crowd came back in the same second. Log: 46 091 refusals in one 60 s window at 01:49 UTC.
2. **One machine can take the whole server.** `lsof -iTCP:6094` at 01:50 UTC: 309 established connections from one worker (192.168.178.163), 123 from another, 114 from a third, the other 13 workers 2 to 34 each. No share per peer.
3. **Uploads, claims and reads share one pool.** A 100 MB upload that is going to be refused (156 k 507 in 9 h) holds a slot while the server reads its body.
4. **A busy 503 poisons the client's connection and shows up as 400 (new finding, reproduced).** The server answers a PUT with 503 before it read the body ("a refused PUT never reads its body", H434). Bun's HTTP client reuses the connection although it was still sending; the rest of the body arrives as the start of the next request and the next request on that connection is answered **400**. Measured with a bare `Bun.serve` that answers 503 without reading: PUT of 1 MiB 0/20 bad, 2 MiB 1/20, 4 MiB 9/20, 8 MiB 9/20, 64 MiB 10/20 (probe `RC1/probe/early5.ts`); with `keepalive:false` on the client 0/20; with curl 0/6; with `connection: close` on the response or a background drain 10/20 still bad. On the real server code (`RC1/probe/live-pressure.test.ts`): 8 of 20 refused 8 MiB PUTs came back 400. The fleet client turns 400 into "refused: the bytes will never be taken" (`verdictOf`), and a 400 on an innocent HEAD/GET is a fault. Neither is counted anywhere.
5. **The fleet client declares the server DOWN when it is busy.** `📡️client/🟦️.ts` `getResult` and `claim` map any non-200 that is not 401/403/404/405 to `down` and append it to the down record; `breaker.downFaults = 2` within 15 s makes `usable()` false for 15 s. Two 503 therefore pause the whole fleet tier of that machine, which is exactly the positive feedback of a saturated server (units compile locally, nothing is shared). Test red on live: `getResult` answers `"down"` for 503, green on stage (`🧪️tests/🚦️busy`).
6. **Where the 56 248 "infrastructure" offload declines come from.** `classifyOffloadStatusV1` classifies every non-OK gRPC code except RESOURCE_EXHAUSTED and FAILED_PRECONDITION as `infrastructure`; the HTTP content client (`🗄️content`) turns any non-mapped status (503, 502, 504, 429 after its 3 retries) into code 14 (UNAVAILABLE) "Content store answered 503". Example in the live log `build-agent.log.1`: `graph-server: upload of generation 0 failed (Content store answered 503 for cas/045fc1...)`. So the 503 storm is a **mechanism-confirmed** source of those declines. The per-decline HTTP status is not recorded, so the share is not measurable; I do not claim a number.
7. The offload client ignores a `retry-after` above `contentRetryAfterCapMilliseconds` (2 s, `🚀️offload/🟦️.ts:118,138`) and then compiles locally; a longer server hint would therefore make things worse, and the content client had no jitter (50 * 2^n ms, 4 attempts).

### 2.2 Memory accounting
`footprint -p 19613` at 02:46 UTC: 5.9 GB, at 03:12 UTC 7.2 GB (dirty, all in "App-Specific Tag 1", the JavaScriptCore allocator; peak 15 GB). The governor judged `bun:jsc heapSize()` (JS heap + array buffers as the engine counts them). The log shows the heap swinging 0.6 to 3.9 GiB every ~30 s ("2.18 GiB above soft", "3.86 GiB above hard 3.84", "618 MiB back below") while the footprint only ratchets up: the allocator keeps the pages of a heap that churns ~100 MB/s, it never goes idle long enough to return them. So the bound measured the part of the memory the engine accounts for, saw the process "back below its bounds" after every collection, and degraded the server into single-exchange mode each cycle for nothing, while the real footprint stood at 1.5 to 1.9 times the hard bound.
What churns: (a) every GET of a stored value up to **4 MiB was read whole into a buffer before the response head** (`REMOTE_CACHE_EAGER_BYTES_V1`), 614 requests of 4 MiB are 2.4 GiB of garbage on slow sockets, outside any budget; (b) sealed exchanges copy the body 3 to 5 times (budget reserves 3), and a sealed upload that the store then refuses with 507 was fully buffered and decrypted first; (c) refused PUT bodies are read and dropped; (d) the periodic scan (index reading at 100 entries/s under load 70, "reading the index, 262 667 entries so far" for 25 min after the restart) parses 300 k sidecars. (a) is fixed here; (b), (d) are follow-ups 3 and 4. The 457 restarts of the ledger are the old self-guard; none is caused by this lane.
Check of the measure: `proc_pid_rusage` `ri_phys_footprint` read by FFI equals `footprint -p` (9 954 KB vs 10 MB on a probe process, test asserts within 10 %).

### 2.3 Why the fleet counted 200 refusals while the server refused 9.9 M
`classifyRemoteCacheRequestV1` counted only 401, 403 and 429 as `refused`; a 503, 507, 502, 504 or a request without any answer returned `undefined` (not counted at all), and the 400 of 2.1.4 is not a refusal. So the fleet line "Remote cache requests refused 0 / 138 / 200" is only the 429/401/403 count. The server's own count (log windows) was right.

## 3. What is staged
**RC1a** (11 files, `stage/a`): new `🖥️server/🚦️admission` (schema with en/de texts, pure controller, JSON vectors, Python oracle, tests) and its wiring in `🖥️server/🟦️.ts`:
- Ceiling kept (614) but a request that does not fit waits in a FIFO queue (as many places as slots, at most 2 s) and runs when a slot frees; only a full queue or an expired wait is refused.
- A peer holds at most 25 % of the ceiling (floor 8), bulk bodies (>= 256 KiB or unknown length) at most 40 %; the status request keeps its slot above the ceiling.
- Refusals carry a reason (`busy`, `peer`, `bulk`, `queue`) logged separately in `🚨️refusals` (the sealed memory refusal is now `memory`), and `retry-after` is 1 or 2 s at random (never above the offload cap, asserted by a test that reads the offload schema).
- A refused request that carries a body is answered after its body was read and dropped (the 400 poisoning above); same in the sealed route (`🔐️sealed`).
- Tests: admission 5 (vectors, Python model on 150 seeded scenarios, limits, spread, en/de), refusals 4, new `🖥️server/🧪️tests/🚦️pressure` 2 (red on live: 8/20 refused 8 MiB PUTs answered 400; green on stage: 0/20 and 40 reads at ceiling 2 all answered 200), existing server test of the old ceiling adapted (wait 50 ms, hint 1..2, German text).
**RC1b** (12 files, `stage/b`):
- `📡️client`: a busy server (429, 503) is a miss / an unavailable claim and never written to the down record (new test `🚦️busy`, red on live).
- `🧮️client-counters`: `REFUSING_STATUSES_V1` = 0 (no answer), 401, 403, 429, 502, 503, 504, 507 count as `refused`; `🛰️fleet/🟦️.ts` also counts a failed request (not an abort); vectors JSON + Python oracle (2 000 seeded requests).
- `🧠️memory`: `remoteCacheFootprintMeasureV1` (macOS `proc_pid_rusage` via `bun:ffi`, Linux `RssAnon + RssShmem`, else RSS), `remoteCacheMemoryMeasureV1` = max(heap, footprint) is the governor's default measure; bounds re-based on real pages: soft 12 % (3.84 GiB of 32 GiB), hard 20 % (6.4 GiB), index share 21 % of soft (keeps 0.8 GiB); Python oracle reads the new policy.
- `📂️entry`: eager read 4 MiB -> 256 KiB, the rest streams with the socket's back-pressure.
**RC1c** (2 files, `stage/c`, not queued): `🗄️content` waits the hint or the doubling pause plus up to half of it at random; test (40 workers, spread >= 25 ms, none below the hint).

## 4. Before / after (load repro `T/🧰️scripts/RC1/load.ts`: real `startRemoteCacheServerV1` in a child process, 120 slow readers of 2 MiB blobs, 24 uploaders of 4 MiB, 200 probers with the content client's retry rule, 20 s, ceiling scaled down; "before" = live code, "after" = live + stage; host load 70 to 90 so throughput is noisy; footprint from `proc_pid_rusage` in the server process)
| run | busy 503 | 400 | peak heap MiB | peak footprint MiB |
|---|---|---|---|---|
| ceiling 200 before | 3 513 of 25 560 (13.7 %) | 2 | 440 | 429 |
| ceiling 200 after | 21 of 12 398 (0.2 %) | 0 | 126 | 165 |
| ceiling 300 before | 0 | 0 | 361 | 462 |
| ceiling 300 after | 0 | 0 | 165 | 144 |
| ceiling 64 before r1 / r2 | 47.2 % / 41.3 % | 4 / 1 | 224 / 349 | 308 / 300 |
| ceiling 64 after r1 / r2 | 46.7 % / 50.7 % | 0 / 0 | 131 / 101 | 187 / 157 |
Reading: at a ceiling above the offered load the queue absorbs the burst (13.7 % -> 0.2 %); at a ceiling far below the load (64 for 344 clients) the refusal share is the load itself and does not change, as it must; the footprint peak is 35 to 70 % lower; no refused upload is ever answered 400. Request counts after are lower because the slow readers now keep their socket as long as the client reads (streamed instead of buffered) and the host was loaded; I do not claim a throughput change. Proof of the live effect needs the land: after it, `grep 'refused .* 503' build-cache.log` splits by reason and `footprint -p <listener>` should stay under the 6.4 GiB hard bound.
Typecheck of the 16 touched files (`tsc -p tsconfig.rc1.json` over the proof overlay): the first run reported only 3 errors in my new tests (fixed), the final run on the staged tree exits 0 with no diagnostics (04:35). Suites on the overlay: admission 5, refusals 4, pressure 2, sealed 12, fleet 16, client-counters 2, entry 2, content-retry 11, client busy 2, memory 12 pass; two failures that are identical on live and caused by the load, not by the stage: server "environment switches a server to read-only" (5 s timeout booting the real command), memory "heap measure costs the same" (wall-clock bound 500 ms at load 90).

## 5. Not done / follow-ups
1. **RC1c is not queued.** Its files stack on CB1b (FS2e -> CB1b both edit `🗄️content`); CB1b's recorded base of `content-retry/🟦️.ts` (772732c4) is no longer live's (b98784ec), so the precheck reports `chain-conflict:🔁️content-retry@RC1c`. Queue RC1c `after CB1b` once CB1b is restaged.
2. Sealed uploads: the route buffers ciphertext, plaintext and inner request (3 to 5 copies) and only then learns from the store that the write is refused (507). Stream the decryption (the format already has `sealStream`) or refuse by the declared size against the CAS state before reading. Largest remaining source of churn.
3. Index scan at 100 entries/s under load: the startup `walkRemoteCacheDirectoryV1` of 400 k entries took > 25 min; while it runs the server holds half-built state. Needs a persisted index snapshot (event-sourced) instead of a re-walk.
4. Per-blob HEAD/GET: `httpRemoteExecutionContentV1` checks existence blob by blob (32 in parallel per operation); the Bazel HTTP protocol has no batch, the gRPC `FindMissingBlobs` of the repo's own execution server would. A batched `v1/cas/missing` route on this server plus its use in `has`/`write` removes most of the ~170 requests/s.
5. A fleet-status line per refusal reason (needs the server counters in `/status`) and the 400/connection-failure counts on the client side.
6. The 507 (OPS1) is the other half of the upload load: while the store is below its reserve every upload is read and dropped.


# RC1 second part (12/06): streamed sealed uploads, persisted index, pin inheritance, RC1c

## RC1c (item 3)
Restaged on live without the CB1b dependency: 2 files (client wait = hint x (1 + up to 0.5) random, test with 40 workers). Precheck OK, queued.

## RC1d (items 2): `📸️snapshot` + store, 7 files
- The store writes the snapshot of its index (key, size, last use, sidecar) to `.retention/index.snapshot.jsonl` at the end of a pass (at most every 5 min) and at close; a restart takes it in as the first walk, so the scan lists names, forgets what left, learns what is new and reads no known file. A damaged or missing snapshot is rejected whole (header, count line, version) and the directory is read in full; a snapshot older than the full-scan interval (1 h) is followed by a full scan at once.
- Measured with 100 000 entries (`T/🧰️scripts/RC1/restart.ts`, busy machine): full scan 11.5 s, restart from snapshot 2.4-3.3 s (what is left is the directory listing). Restart is O(names), no stat and no sidecar read per entry.
- Pin inheritance: pins were written to `.retention/pinned.json` only at the end of a collection and at close, so a generation that was killed left nothing and its pins expired at the next read (OPS1c). Now every pin pass writes them (at most every 30 s, always at close), and the next generation adopts them at open, before the index is read, whether or not the predecessor lives. Test: dead holder released by hand, successor holds the digests at open.
- Schema `📸️snapshot/🧬️schema/🔣️.json` (policy, en/de texts), independent Python oracle (`🧪️tests/🐍️.py`, encode/decode) compared byte for byte, JSON cases (truncated, wrong count, other version, garbage).
- Tests: snapshot 11 pass, restart 5 pass; incremental/handover/pin-ceiling/pin-steady 3/2/3/3 pass. The `🧠️bounded` hook timeout also fails on live under load.

## RC1e (item 1): streamed sealed uploads, 5 files
- Above 256 KiB the client seals chunk by chunk (`sealRequestStreamV1`, the same bytes as the whole seal) and the server decrypts chunk by chunk (`openRequestStreamV1`), hashing the ciphertext once for the reply key. The handler gets the plain chunks as the body of the inner request, with content-length, so the store writes them through its existing single hashing pass. Copies fall from 3-5 (server) + 2 (client) to a few 64 KiB chunks; the buffer budget holds one working chunk (1 MiB), not the body.
- Authenticity: the tag arrives last. The last plain chunk is released only after the tag was checked, so a store that commits at the end of the stream never commits a changed message; `finish()` refuses with 401 and sends no reply. Only PUT and POST are dispatched before the check; every other method is collected and authenticated first.
- Tests (`🧪️tests/🌊️stream`): oracle vectors in 3 chunkings byte for byte, equal to the whole seal around chunk edges, length and hash from the Python model, tamper cases (body, tag, truncation, over bound), 64 MiB upload holds a flat ~0.4 MB retained, handler test (6 MiB, budget peak 5 MiB for five copies of 1 MiB instead of 30 MiB), en/de, and a real HTTP 5 MiB PUT/GET through the server (`🖥️group.ts`, 3 pass). Existing sealed tests 12 pass; tsc exit 0.

## Urgent memory incident (12/06)

Cause: Bun buffers a request body in memory as it arrives, whether or not the handler has read it. Every request that waits before reading (admission queue 2 s, CAS capacity-relief wait up to 8 s, collect in reserve, slow disk) holds its whole body. Measured: 20 x 64 MiB PUTs waiting 4 s peak at about 1.6 GB; an early response without touching the body does not buffer; draining uses no lasting memory. A retry stampede after a restart (pid 8088: about 6 GB within 80 s) multiplies this. Live pid 13396 stays at 0.55-0.8 GB once settled.

Fix (RC1f, queued after RC1a,CB2b because the server file chains through CB2b): `upload-guard` reserves the declared length (or a fallback) from the buffer budget before any wait; on overflow it drains the body and answers 503 with retry-after 1-2 s and en/de text. Flood test in a spawned child: unguarded about 340 MiB peak footprint, guarded about 110 MiB. Oracle: Python scenarios.

Interim knob: `maximumEntryBytes` in `build/🔣️policy.json` (now 1342177280) bounds each body; set about 134217728 (128 MiB) to cut the worst case about tenfold. No env var exists for bufferBytes or concurrency.

RC1b: the heap-measure timing test now counts CPU time (process.cpuUsage, 5 s bound) instead of 500 ms wall time; restaged in place, precheck OK.

## Dead cache role and wedged scan (12/06), RC1h and RC1d2

Log evidence (build-cache.log): the hard-bound exit at 04:46 was supervised (the launcher logged "ended with status 0, starting again in 1 s"). The role then went dark because the restarted child hung: at 05:11:59 and 05:16:59 it logged "reading the index, 1 entries", its socket was CLOSED, its main thread spun in stat() and nothing restarted a child that was alive but silent.

Most likely cause (not reproduced): `casKeeperCountSyncV1` (a `readdirSync` of the holders directory plus one `lstatSync` per holder, on the main thread) was called by the CAS reclaim and the collector for every object, also for objects with one link, while the store collected from 54 GiB to 10 GiB (the cap in force fell 60 to 32.5 to 25 GiB). A synchronous loop of that size blocks the loop, so the 12 s exit timer cannot fire either.

RC1h (queued after RC1d): the launcher of the cache role probes `GET /healthz` of the address the child announced (4 failures in a row at 15 s, a closed or non-LISTEN socket fails the probe), ends a child that announced nothing within 240 s, and ends a child whose index-read progress did not advance for 120 s; SIGKILL follows the shutdown bound, the existing loop starts the next child. The store reports progress in the metadata phase too. `casLinksBeyondKeepersV1` skips the keeper read for objects with at most one link. Tests: Python oracle and vectors for the verdict and for the keeper rule; launcher tests (a role that exits restarts within 5 s, a hung listener within 10 s, a stalled read although the listener answers). 7 pass.

RC1d2 (queued after RC1h): inherited pins enter newest first as the lowest-priority source under the same cap as every other pin; the persisted set is read before the live holders. 6 restart tests pass.

## Cache restart for edited code leaves the fleet cold (12/06), RC1i

Cause: a successor of a hand-over listened at once and read its index behind (`startupScan: "background"`), and its `listening` message made the launcher drain the old process (killed after 12 s). With `reusePort` the cold successor took a share of the connections from the first second, so the fleet saw "reading the index" and 503s (1,834 in 4 s).

RC1i (queued after RC1d2): (1) a successor reads its index to the end (`startupScan: "await"`) before it listens and before it reports `listening`, so the old process serves until the successor is warm. (2) The restart policy of the cache already is 300 s quiet, 600 s maximum deferral and one restart per 900 s since the start of the process; the simulation of the policy is now a regression test against a Python oracle. (3) Before the launcher starts a successor, the serving generation writes its index snapshot and pins (`persistState`, bounded to 5 s), so the successor takes them in (with RC1d and RC1d2) instead of walking the store. Tests: policy simulation vs oracle, startup-scan vectors, checkpoint-before-successor ordering, a server test (successor listens only after its ready event, predecessor answers meanwhile), a store test (checkpoint of an open store). 12 pass with the RC1d restart tests.

## Per-blob batching, signed-registration burst, slot lease (12/06), RC1g, RC1j, RC1k, RC1l, RC1m

RC1g (queued after RC1b,RC1e,RC1f): `POST /v1/batch` carries small cache operations; each keeps its own headers and signature (the envelope grants nothing), only the cache audience batches, the client falls back to single requests on 404/405/501. Client wiring is proven for the signed and the sealed fetch (12 operations leave in at most 2 requests, a bare operation is 401 inside the batch, the execution audience never batches). Proof on the simulated chain (RC1e/RC1f restaged onto it): end-to-end 1, signed wiring 3, sealed wiring 3, sealed group 3, server 11, batch unit 7 pass.

RESTAGE: RC1e (sealed), RC1f (server) and therefore RC1g failed the precheck after CB2b/FS2e/HR1d queued ahead (chain conflicts on sealed and server). They were rebased onto the simulated chain (RC1f is now only the upload guard on RC1a's single admission; RC1e keeps its own discard variant). The earlier bases carried lane-era admission code (lanes, adapt) that is in neither live nor the chain; backups are `RC1/e.old`, `RC1/f.old`.

RC1j (bounded test hook): hypothesis, not proven: a synchronous `rmSync` in the afterAll hook exceeded the 5 s hook timeout; the hook is now async with a long timeout. RC1k: combination test of inherited pins in the pin planner (ceiling = min(blob bound, 40 percent of the cap)); it covers only the planner, OPS1h itself is not queued.

RC1l (after RC1g): the first signed request of a machine a running server has not read starts one read of its registration (single flight); requests that arrive meanwhile wait at most 5 s, report progress every second, leave at once on cancel (the request signal now reaches the verifier through the gate) and are then judged. The burst test without warm-up passes; state machine equals a Python oracle; en/de texts. Cause was the one-second rate limit of `learn`: concurrent callers returned before the read ended and were refused as pending.

RC1m (after RC1l, decision: RC1a admission is the single admission, CB2b is client side only): `during(work)` of a lease gives the slot back while a request waits on a peer read-through or a claim long poll and asks for a slot again (bounded by the admission wait; none free: it finishes without a slot, counted and logged en/de). State machine with Python oracle; unit tests on the real admission; one-slot server test: a claim await holds no slot, a lookup is served at once, the poll still ends on the put. No lane split (work/transfer/wait) was brought over: nothing measures the need; revisit if holds by kind show long polls or transfers starving work.

TRAIN HAZARDS found by composing the closure over live (the precheck passes them or reports them only later): GVF1c on land/gates; FO1e on offload/checkout-test tests; N5f on offload and unit-cache fleet client; LT2d on door, operations catalog and door schema; FX9d on native-build admission and door startup tests; FS2e and CS1b on cas/collector; FX18h on land/baseline; CB1c on remote-cache server, remote-execution content and server tests; CB2b on sealed and on unit-cache fleet client busy test (add/add). RC1a admission vs CB2b admission overlap is resolved by the decision above. The proof stage limit of 512 files means a proof needs `--for` with few tests; a Python oracle that a test spawns must be named in `--for` (not found by the closure).
