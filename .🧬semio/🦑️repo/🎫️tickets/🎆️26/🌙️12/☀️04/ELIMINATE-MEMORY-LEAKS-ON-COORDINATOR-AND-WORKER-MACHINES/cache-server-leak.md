# Cache Server Leak: Sidecar `cache` Role

Scope: the sidecar `cache` role
(`🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts` → `startRemoteCacheServerV1`).
All paths below are relative to
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` unless absolute.

## Symptom

Measured after 1 h of uptime:

- phys_footprint was 8.6 GB.
- The JSC heap was 7.7 GB.
- The store held 563 k index rows, 465 k slots and 284 k `bySlot` rows.
- The heap after each GC kept rising, from 0.4 to 3.2 GiB.
- There were 366 restarts.
- On each handover the old child stayed alive for 3+ min while the successor re-read the whole index before it listened.

## Root Causes

1. **One parsed object graph per entry.** The index kept the parsed sidecar meta of every entry, plus:
   - one `Set` per slot in `bySlot`;
   - `born`, `refCache`, `blobSizes` and per-entry verdict objects;
   - eight digest-keyed `Map`/`Set`s: `fresh`, `superseded`, `adopted`, `overlap`, `released`, `lastPinned`, `graphProtected`, `index`.

   A probe of the real sidecars (`cache-probe-metas.ts`, output in `🗑️generated/cache/probe-real.txt`) measured 60 k entries:

   | | Bytes per entry | Heap cells per entry |
   |---|---|---|
   | Parsed metas | 2502 | 19.1 |
   | Compact index (now) | 1103 | 0.57 |

2. **Nothing bounded the entry count.** Collections were bounded only by bytes. With large disks the byte bound never triggered, so there were no evictions after Dec 2 (`🗑️generated/cache/facts.jsonl`), and the index grew with every new action.

3. **Each collection pass re-read every file.** `liveRemoteCacheReferencesV1` re-read every action result to find live blobs. That cost transient allocations proportional to the whole cache, every time.

4. **Three tables were never pruned:**
   - `capped` cool-off rows in `🎟️claims`;
   - `adopted`;
   - `born`.

5. **A successor waited for its full scan before it listened.** `startupScan:"await"` was forced on successors. The scan took 3–8 min on large caches, and the old child kept its full heap all that time.

6. **Each loop turn leaked one abort listener.** These are the hand-written abortable sleeps in `🌐️remote-cache/🧭️peers`. The peer exchange polls every 1 s, and each turn left one listener plus its closure on the long-lived server signal.

7. **Composite signals stayed alive after they fired.** Bun keeps an `AbortSignal.any` composite alive after it fires (the unit-cache audit measured 3,829 vs 3 live signals over 40,000 calls). Composites built from a long-lived signal were created at these sites:
   - `💾️store` `writeSignal()`, on every write;
   - `💾️store` `judge`, on every staleness judgement;
   - `🧭️peers` `directPeerTransportV1.get`, on every peer read;
   - `⌨️command`: probe, status and evidence.

   Bun does not call the JS `addEventListener` for `AbortSignal.any`, so listener counts cannot show this leak. The new test counts the composites directly.

8. **Provenance rows outlived their entries.** `🧾️provenance` kept one row per stored key until a cap of 500 k; no removal path ever dropped one. The server also recorded rows for `cas` blobs that its host store holds and the cache store never removes. So the rows grew forever, beyond the bounded index.

9. **The tombstones sat outside the budget.** The `retired` map (blob hex string → cause object, up to 200 k) sat outside `indexBytes`. It was a fresh `Map` copy on every record, and each blob had its own cause object.

## Heap Evidence

The probe is `cache-heap-stream.ts`. Each round puts 250 entries of 3 blobs each, then runs one collection; there are 16 rounds. The heap is measured after a forced GC.

| Store | Heap, round 0 → 15 | Growth |
|---|---|---|
| Old (`🗑️generated/cache/heap-old.jsonl`) | 8.35 → 20.82 MB | ~3.3 KB/entry, still rising |
| New, uncapped (`heap-new-uncapped.jsonl`) | 8.04 → 10.75 MB | ~0.72 KB/entry |
| New, capped at 1024 entries, plan to 921 (`heap-new.jsonl`) | flat 8.2–8.8 MB | none; one GC outlier at 13 MB |

## Changes

### Compact index

`🌐️remote-cache/🗂️index/🟦️.ts` (new) defines `RemoteCacheIndexV1`:

- Typed columns plus an Int32 arena.
- A digest table of raw 32-byte digests in open addressing:
  - the hash is spread over all 8 words (a prefix hash had made padded test digests probe quadratically);
  - non-hex names (slots, toolchains) are held as text ids in the same id space;
  - `pause`/`resume` park freed ids during a scan or collection.
- `RemoteCacheDigestMapV1` is a digest-id-keyed map that holds its ids. It replaces every digest-keyed Map/Set of the store.
- Tests:
  - `🗂️index/🧪️tests/🟦️.ts`;
  - a Python oracle `🗂️index/🧪️tests/🐍️oracle/🐍️.py`, which is the language-agnostic check against a JSON fixture.

### Store

`🌐️remote-cache/💾️store/🟦️.ts` is rewritten around that index:

- **Index and maps.** `index`, `slots`, `bySlot`, `born`, `refCache`, `blobSizes` and the verdicts now live in `RemoteCacheIndexV1`. The pin and handover sets are `RemoteCacheDigestMapV1`s. `graphProtected` became row ids plus a byte sum.
- **Entry cap.** The new option `indexBytes` sets the cap:
  - `entryCap = max(1024, floor(indexBytes / max(256, measured bytes per row)))`, using 1200 B per row until the index is measured.
  - `sizeTrigger` also fires when the cap is exceeded.
  - A collection plans down to 9/10 of the cap.
- **Reclaim liveness.** It uses `digests.referencedBy(id)`, kept up to date by `learnRefs`, which reads each entry's refs once. The per-pass full re-read is gone.
- **Startup.**
  - The startup scan is a mark-sweep under `index.pause()` using the visitor walks, with no transient maps.
  - Collections are gated until the scan is done, and `indexed()` resolves at that point.
- **Pins and shedding.**
  - `pinLive` drops `fresh` and `adopted` once scanned.
  - `shed()` shrinks the index.
- **Abort signals.**
  - `writeSignal()` is replaced by `write(work)`, which wraps `withDeadline(budget, options.signal, work)`. Each write holds one listener for its own duration.
  - `judge` links `options.signal` and `closing.signal` to one controller with `followAbort` and releases both links in `finally`.
- **Diagnostics.** `memoryRows()` reports every structure: index, slotted, digests, indexBytes, entryCap, protected, superseded, created, released, fresh, pinned, retired, inflight, adopted, overlap, phases.

### Collection, retention and pins

- `🌐️remote-cache/🧹️collector/🟦️.ts`:
  - `walkRemoteCacheDirectoryV1` is a visitor walk; `scanRemoteCacheDirectoryV1` is built on it.
  - The planners are generic over digest ids and take `RemoteCacheBoundsV1.maximumEntries`.
  - Lookups are `{get}` adapters rather than Maps.
- `🌐️remote-cache/🏷️retention/🟦️.ts`: `walkRemoteCacheMetaV1` is a visitor walk; `scanRemoteCacheMetaV1` is built on it.
- `🌐️remote-cache/⚖️pin-budget/🟦️.ts`: `planRemoteCachePinsV1<R>` is generic over ids.

### Memory budget

- `🌐️remote-cache/🧠️memory/🟦️.ts`, `🧬️schema/🔣️.json` and `🧪️tests/🐍️.py`: the policy adds `indexPercentOfSoft: 40`, and the bounds add `indexBytes`.
- `🌐️remote-cache/🖥️server/🟦️.ts`:
  - It passes `indexBytes` from the memory bounds, or from the new server option.
  - It no longer forces `startupScan:"await"` on successors, so a successor listens at once and the old child can exit right away.

### Provenance

`🌐️remote-cache/🧾️provenance/🟦️.ts`:

- `ProvenanceV1` gains three members:
  - `forget(namespace, kind, key)` drops the row in memory and appends a `{n,k,y,d:1}` line to the journal. A reopen replays forget lines, and compaction writes only the live rows.
  - `retain(present)` drops the rows of entries the store no longer holds.
  - `entries()` returns the row count.
- `💾️store/🟦️.ts`:
  - `useOrigins` takes `RemoteCacheOriginsV1 {origin, forget}`.
  - The single removal choke point `forget(relative)` tells the provenance. It covers eviction, collection, retirement, explicit `remove`, vanished files and the startup mark-sweep.
  - New `contains(namespace, kind, key)`.
- `🖥️server/🟦️.ts`:
  - It wires `forget`.
  - It calls `retain` once the store is `indexed()`, so rows of entries removed while no server watched also leave.
  - It records provenance only for entries the store holds (`store.contains`). Blobs kept in the host CAS have no row.

### Tombstones Inside the Budget

`💾️store/🟦️.ts`:

- **Storage:**
  - `retired` is a `RemoteCacheDigestMapV1<StaleCauseV1>` over the index's digest table: raw 32-byte digests, no hex strings.
  - Each distinct cause is held once (`causes`), shared by every blob it retired.
- **Budget:**
  - `entryCap = max(1024, floor(indexBytes / (row + tombstone)))`, where tombstone = 96 B + the measured cause bytes per tombstone.
  - The tombstones are trimmed (oldest first) to at most `entryCap`.
  - Index rows and tombstones together stay within `indexBytes`.
  - Without a budget the old 200 k limit applies.
- **Judge:** reads tombstones through a `{get(hex), values()}` view. `🏷️retention/🍂️staleness/🟦️.ts` types `retired` as that view; a `Map` still fits it.
- **Diagnostics:** `memoryRows()` adds `causes` and `tombstoneBytes`.

### Pin Passes

`writePins` rebuilds `lastPinned` from digest ids (`set(id)`) instead of re-interning hex strings. One temporary hex list per pass is kept: the host CAS API `host.pin(holder, hashes, …)` takes hex digests. `persistPins` writes hex because `pinned.json` stores hex.

### Claims

`🌐️remote-cache/🎟️claims/🟦️.ts`:

- The sweep prunes expired `capped` cool-offs.
- Restore skips expired ones.

### Sleeps and signals outside the store

- `🌐️remote-cache/🧭️peers/🟦️.ts`:
  - The local leaky `wait` is gone. Both poll loops use the shared `sleepUnlessAborted`.
  - The direct transport links each probe's own signal and the caller's signal to one controller with `followAbort`, and releases the links in `finally` after the body is read.
- `🌐️remote-cache/⌨️command/🟦️.ts`: the probe, server status and evidence reads use `withDeadline`. The evidence `get` now takes a reader, so the body is read inside the deadline.

### Composites Kept on Purpose

Two sites in `🌐️remote-cache/🧶️nx/🚦️single-flight/🟦️.ts` still build `AbortSignal.any` composites:

- `guarded`: the first-byte timer, the overall timeout and the request signal.
- `call`: the request signal and the deadline.

Both are kept because they meet all three conditions:

- **Fetch-only:** each composite is passed only to `fetch`.
- **Body after return:**
  - `guarded` returns a response whose body is streamed to the client through `new Response(response.body)`.
  - `call` returns a response whose JSON is read by the caller.

  A `withDeadline` would release before the body is read.
- **Short-lived sources:** the sources are the incoming `request.signal` and timers, never a long-lived server or store signal.

## Tests

The full run is `cache-run-suites.sh 1 20`, `21 40` and `41 61`. It runs `bun test <file> --timeout 300000` once per file over all 61 test files of `🌐️remote-cache/`, in the foreground. The rows are in `🗑️generated/cache/suites-final.txt`. Earlier partial runs are in `final-tests.txt` and `signal-tests.txt`.

Result:
- 59 files are green.
- `📐️blob-bound/🛡️graph-class` has 2 failures. They also fail on the old store (see below).
- `🖥️server/🧪️tests/🚧️admission` has 1 failure, from a concurrent CAS change (see below).

The suites that cover this work:

- **Index:** `🗂️index/🧪️tests`, 6, with the Python oracle.
- **Collector:**
  - `🧹️collector/🧪️tests/🔢️entry-cap` (new), 3. It holds a fixture `🧫️fixtures/🔣️.json`, a Python oracle `🐍️.py`, and a check that the result equals the oracle over 300 seeds.
  - `🧹️collector/🧪️tests/🛡️young-first`, 6.
  - `🧹️collector/🧪️tests/💎️keep-value`, 5.
- **Store, `💾️store/🧪️tests/🧠️bounded` (new), 3:**
  1. The cap is held: 1400 puts leave ≤ 921 entries; the newest entry stays and the oldest leaves.
  2. Steady state: 12 rounds of 250 puts, reads and collections:
     - the heap stays within 8 MB from round 5 on;
     - every auxiliary map stays ≤ 2× the cap;
     - digests stay ≤ 4× the cap.
  3. **Signal:** 400 entries (1200 writes) plus a collection on one long-lived signal:
     - 0 `AbortSignal.any` composites are made from that signal;
     - 0 listeners are left;
     - at most 2 listeners are live at any time.
- **Store, other suites (all pass):**
  - `⏳️responsive` 6;
  - `🌡️pressure-relief` 2;
  - `📌️pin-ceiling` 3;
  - `🔄️incremental` 3;
  - `🛡️consistency` 4;
  - `🤝️handover` 2, rewritten for the background successor: it listens with 0 entries, reads from disk, a collection evicts nothing before `indexed()`, and the full index follows;
  - `🧽️orphans` 2;
  - `🫧️pin-steady` 3 (196 s → 4 s after the hash fix).
- **Retention:**
  - `🏷️retention/🍂️staleness` 6;
  - `🏷️retention/🧪️sharing` 3;
  - tombstones 2.
- **Budget and claims:**
  - `⚖️pin-budget` 10;
  - `🧠️memory` 10;
  - `🎟️claims` 9, including the new law that a lifetime-cap cool-off leaves the table once it ends.
- **Provenance:** `🧾️provenance/🧪️tests/🪦️forget` (new), 3. It holds a fixture `🧫️fixtures/🔣️.json` and a Python journal-replay oracle `🐍️.py`. It checks:
  - 20 cycles of 500 records and 450 forgets leave rows equal to the live keys, in memory and after a reopen;
  - the journal stays compacted;
  - `retain` drops what the store no longer holds, also across a reopen.
- **Store, `🧠️bounded` test 4 (new):** 8 rounds of 300 entries with collections on a store capped at 1024 entries, recorded as the server does. After every round the provenance rows equal `usage().entries`, and a reopen plus `retain` agrees.
- **Retention, `🪦️tombstones` test 3 (new):** 6000 seeded tombstones under budgets of 1 B and 4 MB:
  - retired = min(6000, entryCap);
  - 2 shared causes;
  - cap × 1200 + tombstoneBytes ≤ budget;
  - the newest tombstone is kept and still retires its consumer.
- **Peers:** `🧭️peers` 16, including the new law that a cancelled poll loop leaves no listener and holds at most 1.
- **Command:** `⌨️command` (served-home 2, status-text 5, verify-remote 5).
- **Single-flight:** `🧶️nx/🚦️single-flight` 15 + 5 + 2.
- **Server:** `🖥️server` (restart 3, heads 5).

Type check: `tsc -p cache-typecheck.tsconfig.json`, output in `🗑️generated/cache/tsc.txt`. It reports no errors under `🌐️remote-cache`. The 10 errors it does report are all outside this area: `⚡️caching`, `🛰️sidecar/🚦️ready`, `🧭️invocation` and `🩺️preflight`, which other agents are editing at the same time.

### Failing Without This Change

These failures were checked against the old store copy:

- **Graph-class tests in `📐️blob-bound/🛡️graph-class`:** "a lookup refreshes a head" and "an evicted graph entry is journalled". They also fail with the old store, because keep-value favours small heads.
- **`🏷️retention/🧪️tests/🔗️restorable` property test:** it also fails on the old store (at round 7; the new store failed at round 12). It is random and passed 10/10 in the final run.

This failure comes from a concurrent change outside this area:

- **`🖥️server/🧪️tests/🚧️admission`**, test "a 507 names the bound…". It expects a 1 MiB CAS PUT over a 4 MiB cap to be refused, and it now gets 200.
  - It passed in this session's earlier run at 04:05, with the new store in place.
  - Calling the same guard and CAS setup directly, without the cache store, also admits the PUT (`admission-probe.ts`, in the scratchpad).
  - So the change is in the CAS guard and classes (`🗄️cas/🗂️classes`, edited by another agent after 04:05), not in the remote-cache.

These earlier failures came from the environment; all of them passed in the final run (restorable, retention, collector, provenance and lag are green now):

- `📐️blob-bound` "server bound is a share of the cap": the disk is 96 % full.
- The retention crash test and the collector cancel test: 5 s timeouts under fleet load; both pass with `--timeout 120000`.
- The `🧾️provenance` timeout.
- `🖥️server/⏱️lag`: the test passes; the `afterAll` removal of 50 k files times out.

## Open Items

- **Host pin API:** `host.pin` and `pinned.json` take hex digests. That is one transient hex list per pin pass, made in the CAS store API outside this area.
- **Per-entry planner rows:** the collection planner still allocates one transient row object per entry per collection. This is short-lived garbage, not retained.
- **Restorable property test:** flaky on the baseline too (see above).
- **Fleet verification:** not done in this session, because live fleet processes were not restarted. Once the sidecars restart on their own, confirm with `sample-footprint.sh` that phys_footprint and the post-GC floor stay flat and that `memoryRows().index` stays ≤ `entryCap`.
- **Admission test:** the `🚧️admission` failure belongs to whoever is changing `🗄️cas/🗂️classes` and the guard.
- **Provenance outside the index:** the rows are now as many as the store's entries, but they are a JS `Map` of strings outside `indexBytes`.
- **Generated files:** this agent was told not to sweep the ticket's `🗑️generated` folder, so `🗑️generated/cache/` is still there and the coordinator should remove it when the ticket closes.
