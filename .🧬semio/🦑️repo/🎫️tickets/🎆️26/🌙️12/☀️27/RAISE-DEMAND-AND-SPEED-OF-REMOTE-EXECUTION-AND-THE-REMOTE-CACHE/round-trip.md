# Where the time of one offloaded Rust unit goes (2026-12-27)

M = measured, I = inferred (from code plus measured numbers). Seconds are **means per unit** unless said otherwise.

## Short answer

- A unit takes 35.6 s on average; the compiler runs 1.4 s of it (M).
- 5a8 should save about 8 s of those (I).
- The largest remaining block is time inside the execution but outside the worker's own clock that no log splits (about 8 s, I).
- Then: worker input fetch (5.2 s, M) and download and write (3.2 s, M).

One correction to the starting numbers: `bytesUploaded` in `offload.jsonl` is a **count of blobs**, not bytes (`bytes.uploaded=built.uploaded`, `uploaded:rows.length`). A unit sends p50 9, p90 45, mean 19 blobs.

## Breakdown (3313 `offload-run` rows, 21:36 to 04:34 local)

| Part | Mean now | p50 | p90 | After 5a8 (I) | Source |
| --- | --- | --- | --- | --- | --- |
| plan | 0.7 | 0.4 | 1.5 | 0.7 | M, log |
| client upload | 6.1 | 4.2 | 13.9 | ~2 | M, log; after = I |
| scheduler prepare | ~6 | | | ~2 | I, inside "away" |
| queue wait | ~1.5 | 0.001 | 3 | ~1.5 | I, scheduler percentiles |
| rest of "away" | ~8.5 | | | ~8.5 | I, residual |
| worker fetch | 5.2 | 3.1 | 12.2 | 5.2 | M, log |
| compiler | 1.4 | 0.9 | 2.8 | 1.4 | M, log |
| worker upload | 2.1 | 1.2 | 4.9 | 2.1 | M, log |
| worker, other | 1.0 | | | 1.0 | derived: queue and execute minus away minus the three phases |
| download and write | 3.2 | 1.7 | 7.2 | 3.2 | M, log |
| **total** | **35.6** | 29.0 | 69.5 | **~27.5** | |

"away from it" total: 16.0 mean, 11.1 p50, 36.0 p90 (M).

## Sub-phases from the code

### client upload (`🚀️offload/📜️action`, `shipOffloadActionV1`)

1. `stat` of every input (entry size limit), then a second `stat` and the digest per file. The unit cache passes a memoised digest (`digestFileV1` with stamps), so hashing is mostly free (I).
2. Encode directory blobs, command, action.
3. `missing` with an `input:` lease: **one HEAD per blob**, 32 at a time. 5a8: one POST.
4. `PUT` of absent blobs, 8 at a time, under the lease.
5. After the execution, `void release()`: **one DELETE per blob** (not in any phase; load on the store). 5a8: one POST.

### "away from it": scheduler and protocol

| Step | Requests | Note |
| --- | --- | --- |
| Client connects, `Execute` stream | 1 gRPC call | If `maximumPreparing` is full, the client pauses and retries |
| `prepare`: read action | 1 GET | |
| read command | 0 or 1 GET | only when the action has no platform; offload actions have one |
| cached result | 1 GET `ac/` | on a hit also the completeness check (tree GETs plus `missing` without lease, HEAD per output) |
| `collectOperationInputsV1` | 1 GET per directory blob, **level after level**, 16 at a time | levels are sequential |
| `inputs.hold` | 1 HEAD per blob with lease, 32 at a time | 5a8: 1 POST. The same blobs the client just leased |
| queue | none | pushed: the worker holds a long poll open and `dispatch()` answers it at once; no poll interval |
| worker takes the task | | `admit`, then `reserve` (host capacity lease) **before** `worker_start_timestamp`, so any wait here counts as "away" |
| refusal | | requeue; the first attempt's time also counts as "away" |
| worker report | 1 POST | `publishResult` (AC write and its output validation) is **not awaited**; `finish()` pushes COMPLETED at once. Lookups meanwhile get the in-memory copy |
| lease renewal, release | `missing` again / DELETE per blob | background, one renewal at a time |

So nothing between the worker's report and COMPLETED waits for the store.

### Inside the worker

Outside the three phases: GET action, GET command. Fetch: GET of each directory blob that is not in the worker's blob cache, then each absent file. Upload: hash outputs, HEAD per output (no lease, so **5a8 does not change it**), PUT.

### download and write (`🚀️offload/🔌️client`)

Sequential: GET per output directory, GET of the root file, GET of stdout and stderr when not inline. Then `writeOffloadOutputsV1`: file GETs 8 at a time.

## Live probe (`round-trip-probe.ts`, 5 repetitions)

Real client code, signed transport, live server. Conditions were bad: hub load 1 min 54 to 62; probe run with `nice`; the cache server had restarted at 03:41Z and was still reading its index shortly before; in the probe minutes 03:50 to 03:55Z its read p50 was 500 to 2000 ms, against a median minute of 200 ms over the seven hours. Treat absolute values as 2 to 5 times a normal hour; the ratios matter.

Input tree: a queued unit from the scheduler journal, **186 blobs, 70 MB** (the log's p50 shipped is 70 MB, mean 138 MB). The other three journal trees were 983 to 1138 blobs (404 to 440 MB). No tree of 190 MB was there, so none was measured.

| Step | p50 | max |
| --- | --- | --- |
| session open, first / memoised (n 1) | 238 / 3 ms | |
| SHA-256 of 70 MB in memory | 76 ms | 277 ms |
| read and hash 136 local input files (34 MB) | 209 ms | 1.2 s |
| `healthz` | 76 ms | 201 ms |
| **missing with lease, live (186 HEAD)** | **23.7 s** | 25.0 s |
| one HEAD inside that (n 930) | 2.7 s | 10.5 s |
| **release, live (186 DELETE)** | **9.0 s** | 14.3 s |
| **missing with lease, 5a8 (1 POST)** | **0.92 s** | 2.5 s |
| **release, 5a8 (1 POST)** | **0.21 s** | 1.8 s |
| scheduler: read action | 0.34 s | 0.43 s |
| scheduler: cached result lookup (all misses; completeness not measured) | 0.22 s | 0.40 s |
| scheduler: action and all directory blobs | 3.5 s | 4.6 s |
| PUT 1 MB / GET 1 MB | 1.34 / 0.73 s | 2.2 / 1.6 s |
| release of 1 blob | 0.89 s | 1.8 s |

Single requests, one at a time (`round-trip-head.ts`, n 10): HEAD 323 ms, HEAD with lease 338 ms, DELETE 414 ms. So the lease write itself is not the cost; the number of requests is.

Directory shape of one queued unit (`round-trip-tree-shape.ts`, n 1): 28 directories, 61 files, 3 levels (1, 2, 25), read time per level 0.85, 2.3, 2.4 s.

Worker input tally of 11 finished units (`round-trip-inputs.ts`, from their cached results):

| fetch ms | files cached | files fetched | MB fetched |
| --- | --- | --- | --- |
| 256 | 0 | 2 | 0.02 |
| 1070 | 24 | 6 (+4 from the local store) | 0.2 |
| 1708 | 0 | 29 | 0.4 |
| 1869 | 9 | 0 | 0 |
| 3208 | 0 | 49 | 1.9 |
| 3797 | 34 | 6 | 1.5 |
| 4673 | 16 | 4 | 0.02 |
| 6279 | 40 | 17 | 5.1 |
| 8810 | 22 | 12 | 2.3 |
| 12043 | 1 | 10 | 3.3 |
| 25238 | 88 | 8 | 8.4 |

Fetch time does not follow bytes or file count. 1.9 s with nothing to fetch points at directory reads and local file placing on a loaded worker (I).

## What the services expose (same hours)

- Scheduler: only queue wait (summaries over the last 512 assignments): median summary p50 1 ms, p90 3.0 s; p90 of the p90s 7.8 s. **No per-stage timing.**
- Scheduler log, fleet-wide, seven hours: 2478 `refused` (memory 1236, queue-order 648, not-ready 430), 2319 `retried`, 344 `declined`. The number of assignments is not logged, so no rate.
- Cache server load profiles (421 minutes): median minute 54 500 requests (27.9 million in total); median minute read p50 200 ms, p95 2 s; write p50 100 ms, p95 2 s; 555 running and 248 queued at peak. p90 minute: read p50 5 s.
- The hub's few finished units after the restart (n 3 to 5): upload p50 4.5 s, away p50 5.1 s. Too few to use.

## How the estimates were made (I)

- Client upload after 5a8: one POST (under 1 s at probe load) plus 19 PUTs, 8 at a time, plus digests: about 2 s.
- Scheduler prepare now: its HEAD set equals the client's (about 4 s of the client's 6.1 s) plus action, result lookup and directory levels (about 2 s). This is the softest number.
- Rest of "away": 16.0 − 6 − 1.5.
- 5a8 also removes about 4 requests per blob and unit (two HEAD sets, two DELETE sets; 744 for the 186-blob unit). Faster answers for everything else should follow; not counted.

## Three largest remaining costs and the smallest change for each (not implemented)

### 1. Rest of "away", about 8.5 s (I): admission and reservation on the worker, refusals and retries, event-loop and stream delays

No code cut can be named honestly: nothing records these apart. Smallest change: have the scheduler report, with the finished operation, the queued and assigned times and the attempt number, and write them into the `offload-run` detail. Files: `🗓️scheduler/🟦️.ts` (`dispatch`, `finish`), `🖥️server/🟦️.ts` (operation message), `🚀️offload/🟦️.ts` (detail line). With the worker's start timestamp this splits prepare, queue, admission and retries. **Saving: 0 s by itself.**

### 2. Worker fetch, 5.2 s (M), and the scheduler's directory walk, about 2 s (I)

Both read one GET per directory blob, level after level. Smallest change: the lease route also accepts an input **root**; the store walks the directories itself, leases everything, and answers the missing hashes and the directory blobs in one response. Files: `🌐️remote-cache/🖥️server/⏳️leases/🟦️.ts` and `🌐️remote-cache/🖥️server/🟦️.ts`, `🗄️content/🟦️.ts`, `🗓️scheduler/🔐️input-leases/🟦️.ts`, `👷️worker/🟦️.ts` (`materialize`). **Saving (I): 1.5 to 3 s in the scheduler, 1 to 2 s in the worker**; in the probe's bad minutes the walk alone was 3.5 to 5.6 s. The file GETs stay.

Cheaper first step for the scheduler only: keep decoded directories by digest in memory in `🔐️input-leases/🟦️.ts` (blobs never change). Saving depends on how often units share directories; not measured.

### 3. Download and write, 3.2 s (M)

Smallest change: in `readOffloadOutputsV1` (`🚀️offload/🔌️client/🟦️.ts`) start the output directory walk, the single files and both streams together. **Saving (I): 0.5 to 1.5 s** (two or three sequential round trips).

## Not done, limits

- No action was submitted and no action result written. The probe wrote five random 1 MB blobs under `input:` leases and released them.
- `missing` on real tree blobs took probe leases and released them.
- The completeness check of a cached result was not timed (no hit among the probed actions).
- Raw outputs: `🗑️generated/round-trip-*`.
