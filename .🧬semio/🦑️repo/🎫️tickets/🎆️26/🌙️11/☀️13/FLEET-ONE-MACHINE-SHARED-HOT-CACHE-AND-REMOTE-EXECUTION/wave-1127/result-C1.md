ready to land: /Users/ueli/semio-wave-sp/1203/C1/stage (queued after U1c; touches store/🟦️.ts and retention/🍂️staleness/🟦️.ts, new test dir 💾️store/🧪️tests/🪣️pass-working-set)

# C1: fleet cache server heap growth (12/03)

## Hypothesis check
shed()/refCache as the retainer is REFUTED as the main cause (live pid 57310: refCache 179 rows, sheds=2 in 51 min; the sidecar-less entries have 0.5 refs on average and cost ~10 ms each, 4 MB per 40 entries). It is only a secondary fault: shed() cleared refCache in the middle of a pass, so those reads were repeated.

## Root cause (measured)
planBlobBound (and writePins) read the size of every referenced blob with one sequential `stat` per hash, and the size table was capped at 262 144 rows. Replay on a 45k-entry slice of the live index: one pass = 421 908 blobSize calls, 375 273 stats (~8.3 per entry), 133 503 sidecar-less reference reads, 442-585 s, heap peak 505-542 MB over 135-200 MB retained. Scaled to the live 538k entries that is ~4.4 M stats per pass: at the 33 stats/s the loaded loop manages (live: blobBound open for 44+ min, only judge/dangling phase marks since 14:14 UTC) the pass never ends, allocates Stats/path/promise garbage for the whole time, and the memory governor (hard bound, 201-505 forced sync Bun.gc) burns the CPU (100 %, 7 s loop stalls). Retained data itself is ~1.5-2 GB (441 k sidecars at ~2.7 KB); the rest of the 6-7.5 GB is the long pass's transient set at JSC's GC growth factor.

## Fix (staged, no restart, no watchdog)
- store: blob sizes are read once, 48 at a time, deduplicated, and kept (a blob is immutable); the per-pass `sizes` Map is gone (lookup = held ? 0 : table). Table trimmed to max(262 144, 16 x index) when the last running pass ends, never mid-pass. Rows prefetched in chunks of 256 (references and sizes in parallel).
- shed(): only drops verdicts and only after the running pass; refCache/blob sizes (cheap, small, bounded by the index) stay, so a shed can never restart a pass. pinLive counts as a pass.
- staleness judge: no filter/flatMap arrays per extern/unit (same order, same verdicts; Python oracle green).
- test pass-working-set (2): shed between and during passes -> zero extra reference reads and zero extra stats; referenced bytes equal an independent Python count over the same entries; table trimmed at pass end.

## Numbers (replay, same 45k-entry slice, nice 10 under load 70-90)
| | before | after |
|---|---|---|
| blobBound phase | 442-585 s | 48.8 s |
| stats first pass | 375 273 sequential | 440 688 at width 48 |
| stats second pass | same again | 0 (table kept) |
| retained after pass (forced GC) | 203 MB | 194 MB |
| heap at end of phase (not collected) | 505-542 MB | 232 MB |
| peak sampled | 505-542 MB | 592 MB (parallel stats in flight) |

The pass is ~10x shorter and from the second pass on costs no stat at all, so the transient garbage no longer lives for tens of minutes. The first cold pass still peaks at ~3x retained; a full fix of that is the 2.7 KB-per-sidecar retained size (slice 2: shrink metas, e.g. keep sources/externs as one interned frozen row list; verdicts as a compact typed array).

## Proof
Touched tests (overlay ~/.l/3f08/boot-C1, nice 10): pass-working-set, pin-steady, incremental, pin-ceiling, consistency, handover, staleness (+python oracle), retention: 40 pass / 0 fail. No `repo land check`.

## Not done / open
- Not measured on the live process (no restart allowed); after landing, read `phases` in .cache/b/p/m/fleet/cache-server/v1/memory-facts.json: blobBound should show seconds, not tens of minutes, and heapBytes should settle near 2 GB.
- Governor's synchronous Bun.gc(true) at the hard bound (stalls of seconds on a 2 GB heap) untouched; candidate for the next slice (async collect + admission only).
- T/🧰️scripts/cache-rss-guard (restart-based stopgap) must be DELETED once this has landed and the live heap is confirmed flat; not deleted yet because it is still the only guard on the box.
- Scripts: T/🧰️scripts/C1/{replay,snap,subset,nometa}.ts. Heap snapshots (bun generateHeapSnapshot) showed reachable heap flat during the pass (170 MB), i.e. the growth is transient garbage, not a leak.
- Process note: I used pkill once early on (matched only my own cp); recorded-pid kills since.
