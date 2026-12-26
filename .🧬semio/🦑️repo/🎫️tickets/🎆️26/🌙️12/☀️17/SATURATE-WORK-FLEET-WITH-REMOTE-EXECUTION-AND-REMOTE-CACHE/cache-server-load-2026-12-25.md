# 🌡️ Cache server load on the hub, 2026-12-25 (20:55 to 22:15 CET)

Hub `g1-server`: 10 cores, 32 GB. Cache sidecar pid 40807, started 16:21:39.

## Measured

### Cache sidecar (27,630 CPU seconds over 4 h 46 min = 1.6 cores on average)

`ps -M 40807`, grouped by the signature of each thread. Matching a thread to its role uses an 8 s `sample`, so the grouping is by inference from matching profiles.

| Threads | CPU seconds | Share | What `sample` shows on them |
| --- | --- | --- | --- |
| main | 12,414 | 45 % | request handling (JavaScript in `bun`, no symbols), `sendto` |
| 10 file-pool threads | about 9,300 (90 % system time) | 34 % | `stat`, `openat`, `write`, `read`, `close`, `lstat` |
| 7 GC helpers | about 2,850 | 10 % | JavaScriptCore heap helpers |
| 3 workers and others | about 3,000 | 11 % | not symbolised |

- Footprint 2.9 GB, peak 4.0 GB. JavaScript heap 1.34 GB, 9.6 million objects. 626k index rows, 1.42 million live digests in 2.18 million slots.
- Request rate: hourly averages of 2,400 to 3,300 per second between 16:00 and 21:00, single minutes to 4,900. 0.5 to 1.2 thousand per second during the measurement.
- 61.7 CPU seconds in 60 s at 1,398 requests per second (1.03 cores).
- In that minute the store counted 27 blob puts and 3 result puts per second, while the server answered 590 write requests per second.
- A 9 minute watch (every 8 s, 21:22 to 21:31) showed 0.45 to 1.19 cores and no peak. No collection phase ran in it (`judge`, `blobBound`, `pins` last ran at 21:03).
- The 250 % peaks were not caught with a profile. The minute with 4,933 requests per second (21:02) is next to a collection pass (`blobBound` 29 s at 21:03).
- Maintenance children: `remeasure-usage` (57 MB, 27 CPU seconds in 3.6 min) and `retire-units`. The 1.5 GB child seen earlier was not identified.

### The rest of the load

`top` at 20:20 UTC had 68 % system time and a load of 70. My own `repo land check` and several wide `find` runs added to it.

| Process | CPU (one core = 100 %) | Measured cause |
| --- | --- | --- |
| `kernel_task` | 80 to 90 % | not examined |
| `nfsd` | 52 to 82 % | 14,000 NFS operations per second in a 20 s window, 10,700 of them `getattr`; 9 hosts have the store mounted |
| replica daemon 50093 | 21 to 44 % | main thread: `manifest_rows`, `lstat`, `memcmp` |
| relay 94862 | 11 to 26 % | `openat` and `getdirentries` on the pool threads (peer journals) |
| `git` (spawned by the Claude app and GitKraken) | several at 20 to 120 % for seconds | status and fetch on this worktree |
| scheduler sidecar 19190 | 9 to 22 % | holds 132 connections to the cache |
| `fseventsd` | 12 to 20 % | not examined |
| `mds`, `mds_stores`, `mdworker` | about 5 to 25 % together | not from the folders below |

### Spotlight

`~/.l`, `/Users/Shared/semio-store`, the repository's `.cache` and `~/.cache` each have `.metadata_never_index`, and `mdfind -onlyin` counts 0 items in each. Nothing was changed. What `mdworker` was indexing was not examined.

## Cause

**Shown**

1. Input leases are still taken and ended one blob at a time. The server has had `POST /v1/leases` since batch 1 of `~/.local/share/semio/unit-key/leases`, but the client half (batch 2) never landed: `OperationInputLeasesV1` calls `missing` (one `HEAD` per blob) and `release` (one `DELETE` per blob), and renews the same way.
2. `cache-digest-churn-stage` never landed. The live `🗂️index/🟦️.ts` still releases a row's digests before it interns the new ones, so pid 40807 does not have the fix.

**Inferred**

- Lease traffic is most of the request load, and the request load is most of the sidecar's CPU. The write rate is about 20 times the put rate, so most writes are not uploads. The 22 December measurement put lease `HEAD` and `DELETE` at about 70 % of requests. I did not count request methods today.
- The effect of the fix on CPU is not measured. It lowers requests, not maintenance or GC of the index.
- The digest fix saves index slots (memory). It is not a CPU fix of any size.
- The high system time comes from many small file operations on a busy disk (42 GiB free, 96 % used).

## Offload refusals (`repo fleet status --section=offload --json`)

`infrastructure` 18,988 and `deadline` 3,337 are totals since the counter files were created (20 and 24 November by their birth times). The event log `.cache/b/r/m/u/<lane>/offload.jsonl` reaches back only to 15:14 today.

In that window: 111 `infrastructure` fallbacks against 7,316 remote runs.

- 105 are `output-blob-missing-or-digest-mismatch`. Median 650 ms in total and 43 ms of download, so the store answered quickly. This is **not** an overload symptom. It looks like action results that point at missing blobs (not shown).
- 6 are `deadline 30000 ms` with 34 to 36 s of execution. Load may cause these; not shown.

The older totals cannot be attributed. Separately, the land check logged `Fleet observation exceeded 8000 ms` waiting for scheduler polls and the replica divergence report, which **is** consistent with overload.

## Change

Stage `/Users/ueli/.local/share/semio/cache-load-stage`, not landed (the coordinator batches landings).

- `🌐️remote-execution/🗄️content`: `missing` with a lease intent and `release` send one request per 4,096 blobs. `has` keeps its optional intent.
- `🌐️remote-execution/🗓️scheduler/🔐️input-leases`: documentation of the above.
- `🌐️remote-cache/🗂️index` with its `overlapping-passes` test: the digest churn fix.
- New test `🌐️remote-cache/🖥️server/⏳️leases/🧪️tests` (schema vectors checked against Ajv).
- Adapted tests: `🗄️cas`, `cas-recovery`.
- The server still accepts lease by `HEAD` and `DELETE`. Removing that is a second step, after every scheduler runs the new client; removing it now would leave old clients without leases, silently.

## Gates and tests

| Run | Exit | Result |
| --- | --- | --- |
| `repo land check` (first version of the stage, 21:16) | 1 | `typecheck` failed: `🗄️cas/🧪️tests` line 880, `has` had lost its `intent` parameter (caused by the stage). `lock-sync` failed on lock files the stage does not touch. `tests` gate passed, `suite-law` passed with reds that the live tree has too. |
| `repo stage test` (4 files, same version) | 1 | `cas` 78/0, `lease-custody` 6/0, cache `admission` 4/0, `content-retry` 15/1 |
| `repo test-file` `content-retry` on live | 1 | the same 1 failure (256 against 0), so it is not caused by the stage |
| `repo land check` (current stage, 22:00:56) | none | ended by the coordinator (memory guard). `lock-sync`, `debug-lines`, `dangling-imports`, `limits` passed; `typecheck` did not finish. No verdict. |

**The current stage is not verified.** `has` got its optional `intent` back and the `🗄️cas` test was adapted after the last test run.

## Restart

None needed to get the fix. The running sidecar (pid 40807) does not have the digest fix, because nothing landed. After the landing the cache and the scheduler restart on their own when code in their closure changes. The scheduler waits for a quiet period (the last change waited 1,830 s), so check that pid 19190 was replaced.

## A 9.4 GB `tsc` with a 2,048 MB booking (22:13)

Pid 82043 had ended when I looked. From the source only: the compiler heap may reach `min(12,000 MB, 60 % of the host)`, so 12,000 MB on the hub (`🔬️typecheck/🔣️.json`), while the booking comes from the learned or default figure of the `typecheck` gate (`🛂️capacity`). A booking far below the heap bound is therefore possible. Whether the hub takes typechecks as a worker: not determined.

## Open

1. Land the stage, then measure requests per second and sidecar CPU again.
2. Second step: drop lease by `HEAD` and `DELETE` on the server (batch 2 of the old package, server file and admission test).
3. Profile a peak above 200 % with a collection pass running.
4. Missing output blobs: find which action results name them.
5. `nfsd` `getattr` rate: which machines scan which folders.
6. Already red on the live tree: `content-retry` ("completed requests release deadline links"). The `lock-sync` failure of 21:16 (two `✏️s/…/🪺️nest` packages missing from three lock files) was gone at 22:00.
7. The claims of `cache-load` on the 8 staged files are still held for the landing.
