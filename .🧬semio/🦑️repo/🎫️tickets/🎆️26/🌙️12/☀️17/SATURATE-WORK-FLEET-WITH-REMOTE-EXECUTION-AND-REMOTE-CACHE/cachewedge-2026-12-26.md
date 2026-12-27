# 🩺️ cachewedge, 26 December: why the shared cache server gets stuck

## Cause (measured)

- When the host store is over its cap in force, every write that is not an input lease goes through the `refuseOverCap` branch of `🗄️cas/🚦️guard` `admit()`. It called `casPinnedBytesSinceV1` once per write: parse the 14.8 MB pin file `remote-cache-live-*`, then `lstat` object by object. No sharing, no bound, the write's deadline ignored.
- One call on the live store, read-only: **71 s** at load 56. Its result equalled the whole offered amount, so the verdict was "refuse" anyway.
- Hundreds of writes did this at once and held all 614 slots. Load profiles show writes of 2,774 s and 3,077 s. Reads got 503.
- Jams began after the cap in force fell to 15.5 GiB with about 15 GiB held (15:06Z). They ended when the cap rose.
- Not the cause: `cache gc`, request bodies of clients that left (Bun 1.4.2 fails those reads, probed), signature workers.
- Inferred, not measured: that the jam of 14:10Z had the same trigger.

## Fix (stage `~/.local/share/semio/cache-wedge-stage`)

1. Guard: one pin walk per census, shared by all writes, again after 300 s in the background. A write waits at most 2 s from the start of the first walk, then counts everything offered as pinned (507 at once). `admit()` ends with the write's own signal.
2. Admission: writes hold at most 75 % of the slots and of the queue (460 of 614); reads keep the rest.
3. Self-check `🖥️server/🩺️stall`: a full set of slots (all, or the write share) with nothing finished for 120 s: the holders are named in the log (English and German), those older than 120 s are answered 503 and their slots return. No restart is built in.
4. `📏️sizing`: no byte bound is set before the index is read (see below).

## Tests (single files, on the overlay)

- New `📌️shared-pin-measurement`: with the old guard (only the test port added) 5 cases fail (200 and 800 walks instead of 1; the hanging case times out and the run never ends). With the fix 7 of 7 pass. Python model agrees.
- New `🩺️stall`: 7 of 7, including a real server whose writes hang on the host store, and a Python model.
- Changed expectation: the file-budget test in `🖥️server/🧪️tests` fills its 2 slots with writes, so it now sets `writePercentOfCeiling: 100`.
- Also green: remote-cache suite 42/42, host store suite 78/78, the guard, server, admission, budget, memory, load-profile, refusals and sizing files.
- Red without this change: `🌊️volume-relief` expects `relieveMachineVolumeV1` in the sidecar; the live sidecar does not contain it.
- Not run: typecheck, `repo land check`, Cargo (hub rule).

## Coordinator's questions

- No environment or policy setting outside the code avoids the walk. Only lever until landed: keep the store under its cap (free disk raises the cap).
- The pin of the dead server `43610` is not stuck: its file was already removed, own-server pins do not count against the blob bound, the listing was an older census.
- The 507s from 15:30Z to 15:34Z were not the cap: after a restart the sizing bounded the index before reading it (2.5 GiB minimum, because host free space is under the 64 GiB floor). The 507 line prints the host store detail, which is the wrong one for this refusal (not changed). Inferred from the timing and the code; the new sizing test covers the mechanism.

## Open, seen on the way

- With host free space under the floor, the derived index bound equals what the index holds, so each collection (to 9/10) can ratchet it down. The retention status counts 369,329 entries dropped for "budget". Not analysed further.
- The over-cap path "admit and evict" spends the census: after its first sweep, over-cap writes are refused until the next census.
- Client 192.168.178.169 held 462 to 500 connections. Which worker that is: not checked.
- While jammed the event loop was busy with `lstat` (process sample), consistent with the pin walks.

## Second jam, 19:05Z: a collection that did not end

- Not the first cause: the cap in force is held bytes + free − 27.8 GiB, free space was 33.6 GiB, the guard's line at 19:04:15 says "fits". Not the memory governor: it throttles sealed exchanges only and there were none; its message came after the slots were full.
- Measured: no store collection completed between 17:20:59Z and the restart (`status.json`, `ledger.json`, `evictions.jsonl` unchanged). Successful writes took up to 70 to 100 s from 19:00Z.
- From code: an `ac`/`nx` write over the index bound awaited `collect()` with no time limit, and every later collection queues behind the running one. With the disk under the 64 GiB floor the bound equals what is held.
- Inferred: the collection crawled in the orphan reclaim, which read and parsed the 11 MB pin file before every removed object (measured 60 to 900 ms per read).
- After the restart the first collection took 2.5 min, 146 s of it in `blobBound` (first stat of every blob).
- Not explained: 6.46 GiB of memory. Ruled out as sole source: unread request bodies (800 MiB sent, 132 MiB held in a probe).

### Stage `~/.local/share/semio/cache-memory-stage` (between 5a4 and 6a)

- A collection has 300 s. At the bound it ends, keeps what it removed (unfinished orphans stay listed), writes a `collection-cut` row and starts again after 30 s. The bound is checked between steps: it ends a crawl, not a single call that never returns.
- A write over the bound waits at most 8 s from the first writer that waited for that collection; after that writes get 507 at once. Reads never wait for a collection.
- A reclaim reads the pin files again only when they changed.
- Vectors: `💾️store/🧪️tests/⏳️bounded-reserve` (crawling and never-ending collection) and `🪦️reclaim/🧪️tests/📌️pins-read-on-change`. Both fail before (2 of 3 each, third is the Python model) and pass after.
- Passed on an overlay of live + 5a4 + first-aid + stage: reclaim, store incremental, host store 78/78, remote-cache 42/42, server 11/11, stall 7/7, snapshot 12/12, index-before-listen. Not run: typecheck, `repo land check`, Cargo, the Rust reclaim.
- Shared with 5a4: `💾️store/🟦️.ts` only (staged on 5a4's version, `after` set). Nothing shared with first-aid or 6a.

## 27 December: 401 answers

- Measured (server `GET /status`, run since 23:21Z): `fleet.denied = {"no-signature": 8161}` and nothing else. No clock, expiry, replay, nonce or unknown-key refusals. No authentication window changed.
- Measured: fleet client counters hold 20 "unauthorized" in 24 h. So the senders do not count: a client without a workspace root, or code that is not the fleet client (inferred).
- Not found: the one frequent path. Read: unit cache wrapper and uploader, worker, scheduler, offload, graph exchange (all pass the signing transport); the `semio` backend sends token-only (not the default tool). The server records neither peer nor path.
- Stage `~/.local/share/semio/cache-auth-stage` (on top of `common-batch-7-stage`, no shared file):
  - the server logs 401s: path shape, header kind, top machines;
  - `remoteCacheFetchV1` never sends a second unsigned request: told `SEMIO_REMOTE_CACHE_SIGNED=1` or after the first `Semio-Fleet` 401 it signs with the identity of the checkout it finds (cwd, then its own module), only for an endpoint that checkout's facts name; else it keeps the request, says so once, and no machine-wide hold follows;
  - the unit cache fleet client always uses that transport.
  - Not covered: the first unsigned request of a short process that was told nothing; callers of `fleetSignedFetchV1` or a raw `fetch`.

## Memory

- Measured (`memory-facts.json`, counted 00:22Z): 26 M objects, 22 M strings, 166,000 promises, 63,590 async generators (one per request body), 22,890 exceptions; 2,900 and 1.5 M strings just after an earlier start. RSS 5.4 GB at 00:28Z, 7.8 GB at 00:30Z; hard bound 6.4 GiB hit at 00:28Z.
- Measured: the collection that began at 23:21Z was still in `blobBound` after more than 70 minutes (only `judge` and `dangling` have finished). Batch 5a7 gives it a 300 s budget.
- Measured: 3,000 each of GET, PUT, `ac` PUT and leased HEAD against a fresh server leave no such retention.
- Inferred: about 60,000 finished or abandoned requests stay referenced. What holds them is NOT found; no fix is staged. The sidecar has no heap snapshot route.
- Not run: the unit cache fleet tests (no result within 560 s at this load; stopped), typecheck, `repo land check`, Cargo.
