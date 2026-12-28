# 🧠️ Memory of the cache server (27 December, 04:43 to 05:00 CET)

## Result: no lasting leak found, but bursts of about 3 GiB

| Claim | How known |
| --- | --- |
| After every excursion above the hard bound (6.4 GiB) the memory came back below 3.26 GiB while the same process kept running, in most runs since 26 December 10:53 (per-run table: rerun over the log); runs lasted 0.3 to 2.6 h, and a run that ended soon after its last peak shows no return | measured, `build-cache.log` |
| 3.26 GiB is the threshold at which the log says "back below", not a measured floor. The true floor is not known | read from the numbers (0.85 of the soft bound) |
| The count "63,590 async generators" is no sign of a leak. `heapStats` counts dead objects that are not collected yet. Each request makes one generator, and the server answers 400 to 2,100 requests a second. On 27 December 04:43, 2 min after a start, it counted 163,967 generators beside 99,325 nonces of the last minutes, with a heap of 0.9 GiB | measured; the explanation is inferred |
| Ten request kinds, 500 each, against an isolated server with a forced collection after each kind: at most 4 generators and 19 promises stay (`leak-probe.ts`). Kinds: health, HEAD hit, miss, leased; PUT, leased PUT; client leaves during GET, HEAD, half a PUT, whole PUT | measured. Not covered: signed and sealed requests, peers, a store over its bound |
| The lease table is not it: 1,055,078 lines on disk, 255 MB heap while loading, 39 MB after a collection, 10 s of parsing (`lease-table-memory.ts`) | measured |
| Bursts: 2.6 GiB in 16 to 18 s (22:13:08 to 22:13:24, 03:06:02 to 03:06:20) | measured |
| What allocates in a burst | NOT found. Two of five began 16 and 48 s after "Disk pressure ... the cache collection starts" |

## What follows

- A restart is not needed to give memory back; the governor does it.
- The batch 5a8 removes most requests (one POST for all blobs of an action instead of one HEAD each) and the repeated parsing of the pin file, so measure again after it is live before anything is built here.
- The next diagnostic is a record at the moment of a burst (object kinds, bytes of bodies in flight, running phase), not a heap snapshot route: a snapshot of a 3 GiB heap stops the server.
