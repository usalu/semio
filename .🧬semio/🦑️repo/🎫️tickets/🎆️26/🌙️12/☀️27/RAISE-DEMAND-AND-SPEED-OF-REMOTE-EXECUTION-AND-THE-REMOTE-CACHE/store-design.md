# 🗺️ Where the shared store should live (proposal, 27 December, about 05:00 CET)

Nothing here is built. Decision needed after the figures have been measured again with 5a8 live.

## Measured now

| Figure | Value | Source |
| --- | --- | --- |
| Room for blobs of the cache | 24.0 GB (22.3 GiB) | status, `boundBytes` |
| New results per hour | 5.9 GB, so the room covers 4 h | status, `retained` |
| Room for the target of 48 h | 283 GB | status, `needBytes` |
| Free disk on the hub | 38 GB, of which 30 GB are a reserve | status, `casCapacity` |
| Action result lookups that found a result whose blobs were gone | since 03:41Z: 1,033 of 10,103 (17 % of the misses); lifetime: 497,034 of 19.2 million (5.7 % of the misses) | status counters |
| Requests for blobs per lookup of an action result, since 03:41Z | 33 | status counters (331,669 / 10,103) |
| Hub network in 5 s at 05:00 | 89 MB/s in, 56 MB/s out | `netstat`, one sample; which program: not known |
| Hub disk | 19,500 and 24,200 operations/s, 250 to 340 MB/s | `iostat`, two samples; which program: not known |
| Memory of the server | 1.4 to 6.4 GB | facts file, log |
| Free disk on workers | m21 109 GB, m14 59 GB, m17 48 GB, m10 37 GB, m20 32 GB | `fleet status --section=hosts` |

Not known: how many misses come from entries that were evicted as a whole. The server classifies them in its answer but does not count them.

## Options

| | A. Stay, with 5a8 | B. Move the whole server to one worker | C. Spread the blobs over several workers |
| --- | --- | --- | --- |
| Hub load | most requests gone (inferred) | also frees about 1.2 cores and 1.4 to 6.4 GB | same as B, the index stays |
| Room | 24 GB | about 70 GB on m21 (inferred: 109 GB less a 30 GB reserve and its own use), 12 h | about 200 GB over five workers, 34 h |
| Cost to the fleet | none | m21 loses 3 to 6 of 16 GB, so most of its compile capacity | each home loses disk and network |
| New failure cases | none | one: the worker sleeps, restarts its tools or fills up | many: homes that miss, leases on two machines, partial results |
| Work | landing | small: the endpoint comes from the published fleet facts | large |

## Recommendation

1. **A first.** Land 5a8, measure for one hour: requests per minute, read latency, share of "blobs gone", round trip per unit.
2. **Count the evicted misses** (small stage: count the class the server already computes). Without this number nobody can say what more room is worth.
3. **B only if** the hub still spends more than one core or more than 3 GB on the server after 5a8, or if evicted misses exceed about 10 % of all misses. Candidate m21; first check that it is wired and stays awake.
4. **C not now.** It pays only if 12 h of room still loses many reused entries.

## B in detail

- **Migration.** Start the server on m21 with an empty store that asks the hub for what it lacks (the read-through between groups exists; between two servers of one group it is not built). Publish the new endpoint in the fleet facts. The hub keeps serving reads until its last entry is older than the room of m21, then stops. No copy of 28 GB, no pause.
- **Way back.** Publish the old endpoint. The hub store is still there until it is removed by hand.
- **Failure of m21.** Clients treat an unreachable store as a miss and compile; offloading stops, because workers get inputs only through the store. So the hub must stay a cold standby: if the endpoint has not answered for 60 s, the hub publishes itself again (only the hub may write the facts, so there are never two owners).
- **Correctness.** Blobs are checked against their digest on read and write. Action results are accepted only while all their blobs exist. Neither depends on the place.
- **Not solved by B:** the scheduler stays on the hub.
