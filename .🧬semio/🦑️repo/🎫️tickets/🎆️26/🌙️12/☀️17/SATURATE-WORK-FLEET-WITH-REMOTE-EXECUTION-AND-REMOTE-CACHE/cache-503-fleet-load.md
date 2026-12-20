# Cache 503 under fleet load: measured causes and fixes (2026-12-19, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RC` = `BUILD/🌐️remote-cache`, `RE` = `BUILD/🌐️remote-execution`, `ID` = `RC/🛰️fleet/🪪️identity`.
Raw data (deleted with the ticket's `🗑️generated`): `🗑️generated/cache-fleet/` (`watch.log`, `health-longrun.log`, `hammer-after.txt`, `*.cpuprofile`, `sample-load.txt`, `stall.log`). Ticket scripts: `cache-fleet-load.ts` (hammer), `health-timer.ts`, `health-longrun.ts`, `cache-fleet-watch.sh`, `ring-sum.py`, `ring-series.py`, `watch-table.py`, `stall-catcher.sh`, `cache-cpu-server.ts`/`cache-cpu-client.ts` (isolated server profile), `cache-fleet-promote.sh`.

## 1. What answers 503 (and what does not)

Before any change, 12/19 19:15 to 19:45 UTC:

| Observation | Number | Reading |
|---|---|---|
| Client-side cache refusals over all workers (metrics rings, last 300 s) | `timeout` 91 to 170, `full` (507) 3 to 18, `busy` (503) 8, `unreachable` 6 | The dominant refusal is not a 503: it is a request the client gave up on. 503 is under 5 % of them. |
| `GET /healthz` of the plain (trusted-LAN) route | never 503; answered before the gate and before the admission; p50 11 ms, p99 126 ms, max 3.1 s under 300 concurrent signed requests | Health cannot 503 by the gate or the ceiling on the route the workers use. The 503 `Busy` on health that earlier notes saw is the sealed route (`POST /v1/fleet/sealed` goes through the admission, and the sealed handler refuses on its memory budget) and the nonce table below. |
| Server log 12:26 to 12:50 UTC: `503 busy` | up to 16 000 per minute (`all slots of the ceiling run`, `the queue is full`); later only `one machine holds its share` (194 in 322 s at 18:12) | The old admission: queue as long as the ceiling, wait 2 s, a peer share that held even on an idle server. |
| Signed-request hammer from one machine (`cache-fleet-load.ts`, 200 concurrent) | 1 625 requests per second, no 503; the health probe on the signed client p50 2.3 s, p95 7.5 s; 300 concurrent: p99 5 s, max 15.8 s | The server delays, it does not refuse: the single event loop is the limit. |
| `top` of the cache process during that load | 100 % of one core at about 1 800 requests per second; `sample` shows the main thread busy for the whole 8 s | CPU bound on one core. |
| Organic load, new load profile (below) | 1 100 requests per second at 19:44, 2 600 per second at 20:04 with 614 running and 393 queued; the process at 87 % CPU | At 20 machines the cache already runs at its single-core ceiling. The fleet itself is the load test. |

Per-request cost (isolated server, `cache-cpu-server.ts` + `cache-cpu-client.ts`, static token, loopback): 56 microseconds. The signed path costs 213 microseconds in `verify` alone (Ed25519 `verify` 173 microseconds, measured `vbench`), so with the rest of the handler a real request costs 500 to 800 microseconds: 1 100 requests per second is already 60 to 90 % of a core.

Causes found, in order of weight:

1. **Single event loop at its ceiling** (about 1 800 to 2 600 requests per second): health, reads and writes queue behind each other, so the clients' timeouts (the 70 % `timeout` refusals) and the offer's health step fail without any 503 being sent.
2. **Synchronous file writes on the loop**: `profile` of the isolated server: `renameSync` of the counter ledger (`BUILD/📈️counter-ledger`, every 5 s) took 2.4 s of 15 s (300 to 600 ms per flush) on the loaded volume. It froze every request for that time every 5 s.
3. **Nonce table swept entry by entry** (`ID/🟦️.ts`): a sweep of 200 000 entries costs 49 ms of the loop; every 1 024 inserts, and, once the table is full (about 1 650 signed requests per second), on every further request, which answered `503 Busy` and did nothing else.
4. **Admission too short**: ceiling 614, queue 614, wait 2 s, and a peer share of 25 % that held even when the server was idle (one busy machine was refused with 40 % of the slots free).
5. **Clients that stop after three tries**: the content client retried a transient answer three times (50 to 400 ms, or the retry-after up to 2 s), so a store that was busy for 5 s failed the operation (`no worker could take the operation: ... HTTP 503 for cas/...` of the play passes p-13 and p-19); the health probe used one connection for its whole deadline.
6. **Cold clients under load**: a fresh `bun` process on a machine at load 60 needs 1.6 s for its first `fetch` (measured), so a wrapper process whose probe window is short times out although the cache answers within milliseconds. This is the part of `timeout` that no cache change removes; the health probe now asks again instead of reporting it (see 2.5).

Not a cause (measured): the hand-over windows (a long-lived prober that crossed the 20:18Z hand-over saw 200 for every probe), reads during disk pressure (the 507 refusal applies to writes only; reads are answered while 50 to 90 writes a minute are refused), and the health route itself.

## 2. Fixes (schema first, vectors plus independent oracle)

### 2.1 Nonce window by buckets (`ID/🪟️nonce-window/`)
- Schema `🧬️schema/🔣️.json`: `bucketMilliseconds` 1000, `maximumNonces` 600 000 (5 000 signed requests per second for the 121 s window; was 200 000). Entries live in the bucket of their expiry; a bucket is dropped whole when its time has passed, so the work is the number of entries that expire, once. A full table answers `full` without a scan.
- `🟦️.ts` `createFleetNonceWindowV1`; `ID/🟦️.ts` `createFleetVerifierV1` uses it (the `sweep` is gone).
- Tests: vectors `🧪️tests/🔣️.json` (6 cases), independent Python model `🐍️.py` (entry gone when the clock reaches the end of its bucket), `🟦️.ts`: vectors, 300 seeded random cases against the model, and a 600 000 entry table in which a request costs under 0.05 ms (the old sweep: 49 ms). 3 pass; the existing identity suite (10) and gate (1) pass.

### 2.2 Admission sized for the fleet (`RC/🖥️server/🚦️admission/`)
- Schema: `queuePercentOfCeiling` 100 to 300, `waitMilliseconds` 2 000 to 10 000 (a request is answered before the client's own 30 s), new `peerContentionPercentOfCeiling` 75: the peer share is enforced only while at least 75 % of the ceiling runs, so a lone busy machine may use every slot nobody else needs. Refusals still name their reason and carry a jittered retry-after of 1 to 2 s (the most the offload client honours).
- Code `🟦️.ts` (`peerContention` in the limits), Python oracle `🧪️tests/🐍️.py`, vectors `🧪️tests/🔣️.json`: the 8 existing scenarios pin the old numbers by their own `policy`, 3 new ones (lone peer over its share, share enforced from the contention mark, ten second wait in a queue of three ceilings). 6 tests pass, including the oracle comparison on 150 seeded scenarios; the real-server admission test (4) passes.

### 2.3 Request rate and latency profile in the log (`RC/🖥️server/📈️load-profile/`)
- One bilingual line per minute: requests and rate, per class (`health`, `read`, `write`, `sealed`) count, p50, p95, p99 and max in ms, refusals, peak running and queued, p95 of the queue wait, status counts. Histogram edges and percentiles are authored in the schema; Python oracle and vectors (5 cases); wired in `RC/🖥️server/🟦️.ts` `entry` (health, admission wait, answer). 3 tests pass.
- This is the measurement the earlier rounds lacked: `grep "load profile" .cache/f/sidecars/build-cache.log`.

### 2.4 Counter ledger off the loop (`BUILD/📈️counter-ledger`)
- The periodic flush writes with `fs/promises` (`writeFile` plus `rename`), `flush` and `close` stay synchronous. In the isolated server the same load went from 1 753 to 2 471 requests per second and `renameSync` left the profile. Test: the timer writes a changed count on its own and leaves no temporary file; 9 tests pass.

### 2.5 Clients wait instead of declining
- `RE/🗄️content/🟦️.ts` `httpRemoteExecutionContentV1`: new `retryWindowMilliseconds`: a transient answer (408, 429, 500, 502, 503, 504) or a failed connection is asked again, with the doubling pause (50 ms to the cap) or the retry-after (cap 2 s) plus up to half of it at random, for 20 s from the first request in addition to the counted retries. Wired in the offload session (`RE/🚀️offload/🟦️.ts`), the scheduler's content and the worker's content (`RE/🛰️sidecar/🗓️scheduler`, `RE/👷️worker`). Schema `RE/🚀️offload/🧬️schema/🔣️.json` `limits.contentRetryWindowMilliseconds` 20 000. The existing content tests (13 of 14) pass; the one failure (`completed requests release deadline links ...`) fails identically at HEAD.
- `probeCacheHealthV1`: one attempt waits `limits.cacheHealthAttemptMilliseconds` (8 000, longer than the backlog of the saturated cache) and a silent attempt is asked again with a new connection until the probe's deadline; a 503 seen before the deadline is reported as the 503 (not as a timeout). Test `RE/🚀️offload/🧪️tests/cache-health-attempt.test.ts` (3 pass; retry and restart-patience files: 8 pass, 1 flaky on a cold first `fetch` under load, see cause 6).

## 3. Delivery

- Promoted three times (`SEMIO_REPO_SEAL=promote env -u ... repo doctor --only=tools --language=en` through `cache-fleet-promote.sh`; the first try lost the promotion lock to another agent): 19:46:13Z (admission, nonce window, content window, load profile), 19:54:05Z (counter ledger), 20:09:06Z (health attempt 8 s). One file held back at its last proven bytes is another agent's (`🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts`).
- Cache hand-overs by the sidecar's own restart (no downtime, health answered 200 throughout): pid 29934 at 19:47:49Z, pid 74023 at 20:03:11Z, pid 9227 at 20:18:37Z (the code of all three promotions).
- Workers: `repo fleet collect g1-m02 g1-m03 g1-m06 g1-m07 g1-m10 g1-m11 g1-m13 g1-m14 g1-m15 g1-m16 g1-m17 g1-m20 g1-m21 --what=implementation --no-wait` at 20:01Z and 20:10Z (13 requests each time).

## 4. Verification (20:00 to 20:36Z, remote passes running, `cache-fleet-watch.sh` one row a minute)

Server side, last hand-over 20:18:37Z (pid 9227), 17 minutes observed:
- `health-longrun.ts` (one long-lived process, a probe every 200 ms): 4 411 probes, all 200, no thrown error; per minute p50 5 to 30 ms, p99 133 to 761 ms (median of the 17 minutes 296 ms), worst single answer 1.8 s. Before: the same route under the hammer p99 126 ms to 5 s with 3 s maxima; the signed client probe p50 2.3 s.
- Server log since 20:03Z: no `503` refusal line at all (the old process logged up to 16 000 a minute), 507 refusals 0 to 90 a minute (writes only). The load profile reports 1 000 to 2 600 requests per second, peak 600 running and up to 393 queued in the busiest minute at 20:04 with the 10 s wait absorbing them, health p99 under 3 ms inside the server.
- Hammer after the change (`cache-fleet-load.ts 300 40`, on top of about 1 000 organic requests per second): 35 754 requests, 894 per second, no 503, no thrown error; signed health probe p50 133 ms, p95 757 ms, p99 1.5 s (before: p50 2.3 s, p95 7.5 s). The tail of the hammered requests themselves (p99 5 to 8 s, max 10 to 11 s) is the saturated loop and is not fixed (section 6).

Worker side (ring sums over all workers, last 300 s, `watch-table.py`):

| time (Z) | offloaded | fell back | `infrastructure` declines | note |
|---|---|---|---|---|
| 20:00 | 186 | 60 | 59 | before the worker rollout |
| 20:05 | 304 | 35 | 33 | server code live, workers old |
| 20:10 | 228 | 12 | 11 | workers rolled (20:01 and 20:10) |
| 20:19 | 220 | 2 | 2 | |
| 20:25 | 154 | 9 | 7 | |
| 20:30 | 266 | 14 | 10 | |
| 20:35 | 444 | 14 | 8 | |
| 20:36 | 453 | 11 | 8 | per worker: g1-m13 6 of 56 offers and the retired g1-m19 2; all other 9 offloading workers 0 |

So on the workers that run the new client the `infrastructure` declines are zero (g1-m03: 84 of 87 offers before, 0 of 45 now; g1-m07: 152 of 156 before, 0 of 58 now; g1-m10, m11, m14, m15, m22: 0), the fleet share fell from 24 % of the offers to 1.7 %. Not at zero: g1-m13 (its `timeout` refusals are 50 in 5 minutes, the highest of the fleet: a loaded machine whose fresh wrapper processes outlive their probe, cause 6; I did not find out whether its ready loop already holds the new code) and g1-m19 (retired).
`queue-timeout` declines fell 181 to 16 to 82 (not mine; scheduler admission).

## 5. Tests run

`ID/🪟️nonce-window` 3, `ID/🧪️tests` 10, `ID/🛂️gate` 1, `RC/🖥️server/🚦️admission/🧪️tests` 6 (+ real-server `🧪️tests/🚧️admission` 4, once 3 of 4 when the machine was at load 63: a timing bound of 1.5 s), `RC/🖥️server/📈️load-profile` 3, `BUILD/📈️counter-ledger` 9, `RE/🧪️tests/🔁️content-retry` + `🎲️content-jitter` 13 of 14 (the failure is at HEAD), `RE/🚀️offload/🧪️tests` `cache-health-attempt` 3, `cache-health-retry` plus `cache-restart-patience` 8 of 9 (the failing case has a 100 ms deadline and fails when the first `fetch` of the process is slow under load). `tsc --strict` on the touched files: no error in them. Not mine and failing: `RE/🚀️offload/🧪️tests/cache-health.test.ts` (missing module `🧮️manifest-closure`), `RC/🖥️server/🧪️tests/📊️status-contract.test.ts` (needs `SEMIO_TEST_ARTIFACT_DIR`).
Third-party oracle: Python models for nonce window, admission and load profile (independent implementations that read only the vectors and the schema); the server log and the metrics rings are the independent measurement of the change; `curl` and a plain `fetch` agree with the signed client on the health route.

## 6. Open (measured, not done)

1. **Single core ceiling.** One process at 87 % CPU at 1 000 to 2 600 requests per second. The signed `verify` is 173 of about 500 to 800 microseconds a request. Next steps in order of gain: (a) verify the Ed25519 signatures on a pool of worker threads (about 25 % of the main thread), (b) serve `GET`/`HEAD` of `cas/<digest>` from read-only processes on the same port (`reusePort` is already used for the hand-over; the nonce window need not be shared for idempotent reads, a replay returns what the first request got) and proxy everything else to the primary, which would take about half of the traffic off the primary (read 60 %, write 40 % of the profile), (c) a client that does not HEAD before every PUT. Until then the queue (10 s) is what carries the fleet.
2. **g1-m13** declines (6 of 56) and the cold-start slowness of wrapper processes under load: a probe in a process that has not yet made its first request should start its clock after that request (or reuse the long-lived `repo` agent's connection).
3. `SEMIO_STALL_PROFILE=1` was not used: after the ledger change and the load profile there was no stall above 1.8 s left to name (the loop-lag watch of the cache logged one 1.7 s stall in 35 minutes).
4. The sealed route (`POST /v1/fleet/sealed`, cross-group) still passes the admission and the 503 `Busy` of the memory budget; the in-group route that the workers use does not. A cross-group health probe should be answered before the admission as the plain one is.
