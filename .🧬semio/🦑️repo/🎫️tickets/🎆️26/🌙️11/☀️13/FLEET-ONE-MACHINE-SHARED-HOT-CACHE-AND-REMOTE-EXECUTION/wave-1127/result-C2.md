ready to land: /Users/ueli/semio-wave-sp/1203/C2/stage (stacked on C1, queued `C2 ... C1`; supersedes nothing of C1, contains C1's store and staleness files as base)

# C2: governor without a GC storm, packed sidecars (12/03)

## Slice 1: memory governor
Root cause: `🧠️memory/🟦️.ts` at level 2 (heap above hard bound) called `Bun.gc(true)` (synchronous full collection) every 4th 250 ms sample. A live set above the bound makes every collection useless, so it repeated forever: 100 % CPU and stalls of seconds on a 2 GB heap.
Fix (schema-first, policy keys `gainPercent` 5, `maxReclaimEverySamples` 240, `maxShedEverySamples` 1200): the governor never collects synchronously (`Bun.gc(false)`, decision `reclaim` is `"async"|null`, callback `reclaim()` has no `full`); a request that does not lower the heap by 5 % of the heap at the previous request doubles the wait before the next request and the next shed (capped at 60 s / 5 min), a gain or a calm level resets it. Stuck live set = one background collection a minute, admission (503) holds the heap. Texts en/de updated. Python oracle (`🧪️tests/🐍️.py`) models the new rules, 150 seeded runs equal; new tests: base cadence while the heap falls, backoff gaps 4,8,16,32,64,128, reset on calm.
Measured (synthetic 456 MB live heap of 3 M objects, hard bound 342 MB, real timer, 25 s, nice 10, load ~55, script `T/🧰️scripts/C2/stall-synthetic.ts`):
| | before | after |
|---|---|---|
| GC calls | 21 sync | 5 async, 0 sync |
| loop stalled > 50 ms (sum) | 9263 ms | 75 ms |
| max loop lag | 814 ms | 75 ms |
| p99 lag | 342.8 ms | 10.9 ms |
| CPU | 29 % | 2 % |
Replay with the opened 85k-entry store slice (stall.ts, 40 s): sync GCs 37 -> 0 (10 async), stalled 7130 -> 5593 ms, max 1290 -> 1091 ms; the remainder is the store's own startup collection work on the same loop, not the governor (the isolated run shows the governor part goes to ~0).

## Slice 2: packed sidecars
Schema `🏷️retention/📦️packed/🧬️schema/🔣️.json` (layout, flags, kinds, pools); module `📦️packed/🟦️.ts`: one `Uint32Array` record per sidecar over shared pools (hash pool 8 words/digest, path pool, row pool for (path,sha) pairs, text pool for non-digest strings), fields decoded on access (lazy), `session()` shares decoded strings/rows while a judge runs, `retire/due` + store `rebuildMetas()` replace the table by a fresh one when retired words >= live words (floor 1 Mi words): pools stay <= 2x live data at any uptime, no restart. `shareRemoteCacheMetaStringsV1` and its generation pool are removed (test `🧪️sharing` deleted, replaced by packed tests). Wired: store `setSlot/dropSlot/clearSlots/scan` (scan packs every sidecar as it is read, so a 538k scan never holds parsed objects), judge runs in a session and builds its entries in slices (collector), `bySlot` holds a bare string for the common single-entry slot instead of a `Set`, pin fingerprint reads `refCount` without decoding.
Tests (independent oracle): Python encoder of the layout equals the records and pool sizes on 600 seeded sidecars (incl. optional fields, 2^40 storedAt, non-digest strings); round trip incl. JSON; judgement of packed == judgement of parsed on 300 sidecars; 8 000 rust-unit shaped sidecars take < 0.2x the heap of parsed objects; store rebuild keeps/stores sidecars; keysOfSlot cases.
Measured on C1's replay slice (85 054 entries, 17 214 sidecars, forced GC, heap snapshot, `retained.ts`):
| | before (C1) | after |
|---|---|---|
| heap | 121.6 MB | 80.9 MB |
| snapshot bytes per entry | 1455 | 1011 |
| objects per entry | 9.7 | 5.6 |
| per sidecar (delta / 17 214) | ~3.0 KB | ~0.7 KB (Uint32Array 10.7 MB + PackedMeta 1.1 MB incl. pools) |
Live extrapolation: 441 k sidecars 1.3 GB -> ~0.31 GB. The rest of the per-entry cost (index key strings and rows, ~1 KB) is the next slice (not touched here).

## Proof
Overlay `~/.l/3f08/boot-C2` (live + stage), nice 10, load 50: 20 files / 102 tests in store, retention, staleness, collector, memory, packed: 101 pass, 1 fail = the wall-clock test "heap measure costs the same..." (500 ms budget, passes alone: 11/11 memory tests). Also timed out at the default 5 s under load, pass with `--timeout 120000`: `restorable` property test (same in C1's overlay), pin/packed tests (given own timeouts).
Adapted existing tests: `⏳️responsive` pin-order test injects its instrumented sidecars straight into `slots` (a packed sidecar cannot count reads of a getter).
Stage typecheck (`stage typecheck`, 54 files): 1 error, `⚡️caching/…/supersession/🧪️tests/unreached.test.ts(23,42)` (json-typed `row.expected` is a string, test-only, imports `judgeStalenessV1` but not a type I touched); 13 more not counted. No error in any touched file. No `repo land check`.

## After landing / cleanup
- Read `memory-facts.json`: `heapBytes` should settle near retained (no 100 % CPU), `phases`, `packedLiveWords`, `packedRetiredWords` in `memoryRows`.
- Once the live heap is confirmed flat after C1 and C2: DELETE `T/🧰️scripts/cache-rss-guard` (restart-based stopgap). Not deleted by me.
- Scripts: `T/🧰️scripts/C2/{stall,stall-synthetic,retained,boot,sync.sh,stagejson.py}`.
