# What the cache sidecar spends its CPU on (22 Dec 2026)

**Result:** real requests, but most of them are avoidable. About 70% are existence checks and lease releases sent one blob at a time for the inputs of each remote action. A fix is built and tested in `~/.local/share/semio/unit-key/leases/`; it is not landed.

## Measured on the hub, 19:20 to 19:27, read-only
Pid 50581 no longer existed. Its successor is 18999, started 18:55.

| Item | Value |
|---|---|
| CPU of the server | 37 s in 60 s, about 62% of a core |
| Maintenance child `collect-store` | 22 s in the same minute |
| Requests per minute (log) | 51,000 to 79,000 |
| Input leases taken per minute (lease files, 5 min) | 30,168 |
| Input leases released per minute | 24,523 |
| Actions holding them | about 81 per minute, median 246 inputs, 90th percentile 1,174 |
| Distinct blobs behind the leases | 15,729 in 5 minutes |
| Action results per minute | 1,028 hits, 790 misses (152 of them: blob gone), 615 stored |
| Blobs per minute | 40,192 hits, 4,278 misses, 4,332 stored |

- Every lease is one signed `HEAD`, every release one signed `DELETE`. The 40,192 blob "hits" are therefore mostly existence checks, not downloads.
- The share of about 70% compares two windows a few minutes apart.
- Shared action results are used: 57% of the lookups hit.

## Fix
`POST /<instance>/v1/leases` takes or ends one action's lease on up to 4,096 blobs and answers which are missing. The lease is still written before the answer.

Same machine, real server and store, token instead of signature, client and server CPU together:

| Inputs | Requests per action | CPU per action | Time per action |
|---|---|---|---|
| 246 | 492 → 2 | 123 → 11 ms | 354 → 38 ms |
| 1,174 | 2,348 → 2 | 571 → 32 ms | 1,348 → 59 ms |

The effect on the live server is not measured.

## Not a loop, not a leak
- "reading the index" repeated until 19:22 because the read after the restart took about 27 minutes. It ended.
- The pin of the dead pid 50581 was gone at 19:26.

## The disk is the larger limit
- Below 27.79 GiB free the server refuses writes with 507: 29,926 refusals since its start by 19:56.
- Free space fell from 27.8 to 18.7 GiB between 19:24 and 19:25, to 7 GB at 19:38, and was back at 22 GB at 19:40 and 27 GB at 19:55. Swap grew from 6 to 12 GB in that time. The rest of the cause is unknown.
- While the store's cap was that low, the server's pin file was empty (19:26 to 19:27), so no stored result was protected from eviction. At 19:56 it held entries again.
- Maintenance passes under disk pressure ran 15 times each and freed between 0 B and about 26 MiB.
- 0.9 GB of `index.snapshot.jsonl.*.tmp` from 20 December lie in the cache server's `.retention`.

## Tests
See the README of the package.

## Added at 20:05
- **Pins:** empty on purpose. The limit for pins follows the store's cap, which had dropped to 2.25 GiB. They refilled by themselves (6,038 blobs at 19:59). 1,587 of 2,000 sampled blobs on the saved pin list were still in the store.
- **Restart:** the cache restarted at 20:00:26 for the running landing, in 16 seconds.
- **507 answers are not what costs the CPU:** at most 1,653 per minute, about 3% of the requests; 100 to 125 per minute at 20:02.
- **No longer pause per machine was built.** Refusals flicker around the reserve. In the minutes to 20:02 about 3 of 100 blob uploads were refused (124 refusals against 4,000 to 5,000 stored per minute earlier), so a pause of minutes after one refusal would drop mostly uploads that succeed. What exists: a refused unit waits 15 s, doubling to 5 minutes, and is offered again for 24 hours; remote builds skip the store for 30 s after a 507; test runs say "fleet store full; running locally" in both languages. Which client sends the refused writes is not recorded by the server.
