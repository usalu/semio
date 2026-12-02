ready to land: /Users/ueli/semio-wave-sp/1201/H441/stage (replaces H434; gate check pending, train checks; 16 bases current at 05:50 12/02 + 12 new files; remove T/🧰️scripts/cache-rss-guard after it lands)

# H441: cache server memory bounded by construction, no restart (replaces H434)
Scripts: T/🧰️scripts/H441 (serve.ts harness = real store/handler/sealed route/provenance/leases on a clone, load.ts fleet-shaped sealed traffic, run.sh, scan.ts, leases.ts, metas.ts). Raw curves: T/🗑️generated/H441/<run>/footprint.txt, metrics.jsonl (delete after reading).

## 1. Measurements (what the memory is)
- Live child (pid 26284, sampled `footprint -p` every 15 s): 0.93 GB at 6 min, 1.1-1.4 GB to 15 min, 2.1 / 2.76 GB at 25-30 min, back to 1.5-1.7 GB: a saw tooth whose peaks reach the guard's 3 GB every 25-40 min (kills logged at 3.28, 3.30, 3.68 GB). 2103 of 2125 MB sit in one allocator region (JS heap + buffers), none in files/stacks.
- Heap snapshot of the real handler on a clone: 388 MB live after GC while the footprint was 1.6 GB: the swing is garbage waiting for collection plus allocator retention, not a leak.
- **Largest retained set: the parsed sidecars (`slots`) of the store**: 16 189 real sidecars cost 5 755 B of heap each (declaration with its source list is 2.2 KB JSON) = 1.67 GB for the 305 k sidecars of the live index. A refresh built a second copy next to it (3.3 GB peaks) and the pre-fix full scan did it every 5 min.
- **Lease state** (`cas/pins readCasTransientsV1`): 427 MB of journals, 2.94 M lines, 84 k digests, 1.5 M rows kept for ever = 266 MB retained heap, rebuilt in full whenever a segment is compacted, and a new map of 84 k entries per call (once per shard).
- Allocation per body byte with GC switched off (`BUN_JSC_useGC=0`, 60 s, 100 req/s): GET 2.39x, PUT 2.83x (live code).
- 503 storms with small bodies (600 workers, ceiling 128) and the stall profiler: footprint flat 200-265 MB, so neither is a leak by itself.
- Ruled out: `Bun.Transpiler` per scan (3000 scans, flat), unit-cache retirement (970 rows here), peers.

## 2. Fix (stage)
1. Sidecar strings shared (`shareRemoteCacheMetaStringsV1`, bounded pool): 5 755 -> 3 696 B per sidecar on real data (-36 %, more at full scale).
2. Lease state settles ended digests (one number each), caches its answer until a segment grows, `dropCasTransientsCacheV1` for shedding: 266 -> 145 MB on the real journals.
3. Sealed replies with declared length are sealed as a stream (`sealStream`, byte-identical to the whole-body seal): reply memory O(chunk); request path no longer concatenates a second copy: allocation per byte GET 2.39 -> 2.02, PUT 2.83 -> 1.94.
4. Hit/miss counts batched per event (100 ms) instead of two synchronous syscalls per hit (the top stall frame of the log).
5. H434's legitimate parts kept: buffer budget, incremental refresh, blob-size cap, peer cap, 30 s temp sweep floor, bounded SIGTERM (deadline thread, 12 s) for ordinary deploys.
6. **Removed**: the self-restart guard (`context.restart/leave`, soft/hard hand-over, memory.json stages). Replaced by `🧠️memory` governor: heap sampled every 250 ms; above soft (6 % of host, floor 2 GiB) it asks the runtime to collect and admits a quarter of the buffer budget; above hard (12 %) it collects fully, sheds caches (sidecar ref lists, lease state) and admits one exchange at a time (others 503 + retry-after); levels end at 85 % of the bound. Typed bilingual records, never a restart.

## 3. Tests (clone overlay /Users/ueli/semio-wave-sp/1201/H441/ov, nice 5, load 50-70)
memory 12 pass (Python oracle: 400 hosts, 150 sample runs), sealed 11 pass (stream == whole, back-pressure, budget release, cancel), leases 3 pass (Python oracle 25 histories), sharing 2, counter-ledger 8, cas hits 2, store/incremental 3, all other remote-cache test files pass except the red-on-live ones (retention restorable, blob-bound graph-class, server admission 507, cas collector timeouts under load). Typecheck: `tsc --noEmit` over all 23 stage .ts files with the repo options, 0 errors (/Users/ueli/semio-wave-sp/1201/H441/tsc3.log).

## 4. Soak (60 min, clone overlay, fleet-shaped sealed traffic: 120 req/s, mean body ~300 KB as the live census, 600-worker bursts every 120 s into a 128 ceiling, maintenance every 60 s, real lease journals; footprint every 30 s, median per 10 min in MB; curves in W/H441-curves/)
| run | 0-10 | 10-20 | 20-30 | 30-40 | 40-50 | 50-60 | max |
|---|---|---|---|---|---|---|---|
| live code, stall profiler on | 304 | 235 | 214 | 239 | 223 | 234 | 901 |
| stage, stall profiler on (stage as of 04:38) | 664 | 795 | 1094 | 1456 | 1374 | 2117 | 2983 |
| stage, stall profiler off (= the stage as landed) | 694 | 504 | 350 | 287 | 288 | 296 | 926 |
- The third row is the delivered configuration: flat at ~0.3 GB after the warm-up, no restart, governor never above level 0 at host bounds (heap 0.4-0.7 GB).
- The second row is a finding: with the always-on JSC sampling profiler the streamed stage grew 0.7 -> 2.1 GB in an hour (heap after GC 0.43 -> 0.69 GB, rest allocator); the runtime exports no stop for that profiler and keeps what it samples. The delivered stage therefore starts it only with `SEMIO_STALL_PROFILE=1` (shared `createStallProfilerV1`, test 2 pass); stalls are still reported with length and open files, only the frames are gone.
- The live-code row is flat at harness scale, so the harness does NOT reproduce the production saw tooth of the old code (1.0 -> 2.8 GB). What it did not contain: the 400 k-entry index (clone existed, a real-scale store scan did not finish in 70 min under load 50-70: scan.ts before/after produced no numbers), the gate signatures and peers. The 1.67 GB sidecar set and the full-scan doubling are measured on real files (section 1) and fixed, but the end-to-end effect on the live index is NOT proven here.
- Governor under pressure was not exercised at host bounds; its logic is unit and oracle tested only (a 700/1100 MB stress run never crossed its soft bound).

## 5. Never ran / open
- `repo land check`, the real cache sidecar with the stage, other platforms, real-scale store scan (see above).
- After landing verify: `footprint -p` of the cache child over 4 h without any guard; `v1/memory.json` shows only soft/hard/calm records; set SEMIO_STALL_PROFILE=1 for one short session only if frames are needed.
- Pre-existing reds (also on live): retention restorable, blob-bound graph-class, server admission 507, cas collector tests that time out under load.
- Delete T/🧰️scripts/cache-rss-guard (the restart stopgap) after this lands; I did not touch it. Scratch: /Users/ueli/semio-wave-sp/1201/H441/{ov,clone*,cas-*} (deleted at the end of this lane).
