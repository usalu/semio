# Cache sidecar memory (g1-server, 2026-12-20)

Status: cause NOT proven, no code changed, no test added (a test that fails without a fix needs the cause). Scope per coordinator: process memory growth only; the store at its cap, queued writes, collection, retention and maintenance belong to the agent of cache-store-at-cap.md and were not touched.

## Measured on the live sidecar (pid 34204, successor of 73497), read-only
- `vmmap`/`footprint` at 28 min: footprint 3.8-4.0 GB, peak 4.8 GB; 4003 MB dirty in "App-Specific Tag 1" (JSC heap and ArrayBuffer storage), Malloc zones 1.3 MB. So it is JS heap and buffers, not native mmap or malloc. 2.7 GB of the region was swapped out.
- `v1/memory-facts.json` (heap types, counted by `heapStats`): minute 3: 5.5 M objects (4.7 M strings, 74 k Promise, 41 k AsyncFunctionGenerator, extra 548 MB); minute 18: 23.8 M objects (21.1 M strings, 289 k Promise, 116 k AsyncFunctionGenerator, 453 k lexical environments, 21 k Error, extra 1.77 GB). The index stayed constant (131-135 k rows, 99 MB, 485 k digests, 34 k lease digests). Pending async work and strings grow about 4x in 15 min while every store structure is flat.
- The memory log shows the governor soft/hard cycling from 12:18 to 15:44; it recycled the old process only after 900 s above the hard bound ("handing the port over"). The recycling exists for the role; it fires late because the bound is judged on a heap that stays high after collection.
- `judge` phase in production: heap +1.0 GB in 50 s; `counted` at 130 k rows.

## Ruled out by reproduction (scripts in this folder)
- `cache-sidecar-memory-repro.ts` (130 k real snapshot rows with sidecars and declarations, real workspace tree, staleness dry-run, open, 3 collections, pinLive): retained heap 34 MB after GC, judge +1 MB in 0.46 s, rss 620 MB (mostly the harness reading the 174 MB snapshot). Index, snapshot restore, judge, pins and collections are bounded and do not hold the 3 GB. The production +1 GB in `judge` is allocation by concurrent requests during its 50 s, not the judge.
- `cache-sidecar-memory-requests.ts` (plain bearer path, 2000 each: cas PUT, ac PUT with complete validation, ac/cas GET, HEAD and DELETE with lease headers, ac misses, aborted slow uploads): Promise 698, AsyncFunctionGenerator 3, heap 12 MB flat.
- `cache-sidecar-memory-signed.ts` (signed fleet clients, 3 x 100 in flight, 3 rounds): heap 8 -> 19 MB with the nonce window filling (strings 16 k -> 76 k), no pending-async growth.
- Bun applies backpressure to unread request bodies (4 x 100 MB PUTs blocked 4 s: server rss 23 MB), so queued writes do not buffer their bodies.
- Read in full and bounded: admission (ceiling 614, queue 1842, bulk share 245), buffer budget (sealed only), signature pool (`maximumPending`), nonce window (600 k), claims waiters, peers read-through (`misses` pruned; no peer in this group), load profile (one window), eager reads (256 KiB), CAS ingest (streams), lease state (147 MB, previous ticket).

## What it is probably not / is probably
Not the index, not blobs per request, not an uncapped listing. The growing population is suspended async functions with about 180 strings each, which none of the request paths I could reproduce create. Candidates not reproduced because they need the production conditions (CAS at its cap, collection holding the lock for 25 min, 1000+ sockets, event loop stalls of 1.6-3 s): handlers queued behind the capped host store (owned by the other agent), and `void collect?.tick()` plus `retirement.tick()` in `🛰️sidecar/🗄️cache/🟦️.ts`, which run unawaited every tick while the loop stalls. Self-inflicted cost to note: `heapStats()` in the facts timer blocks the loop 1.4-4 s per call at 24 M objects.

## Next step needed (not done: needs a restart I was told not to do)
Start the next successor with the stall profiler unset and a heap snapshot trigger (`Bun.generateHeapSnapshot()` written under the ticket `🗑️generated` folder when `memory-facts` shows asyncgen > 50 k), or count pending handlers per phase (admission `active`, `queued`, `publications.size`, `pending`, `leaseReads`) into `memory-facts.json`. Then fix what the snapshot names and add the shared-vector test with a Python oracle.

## Files
Created: cache-sidecar-memory.md, cache-sidecar-memory-repro.ts, cache-sidecar-memory-requests.ts, cache-sidecar-memory-signed.ts (all in this ticket folder). Source files changed: none.
Run: `timeout -s KILL 1200 <bun> ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/cache-sidecar-memory-repro.ts 130000 dry-run`
