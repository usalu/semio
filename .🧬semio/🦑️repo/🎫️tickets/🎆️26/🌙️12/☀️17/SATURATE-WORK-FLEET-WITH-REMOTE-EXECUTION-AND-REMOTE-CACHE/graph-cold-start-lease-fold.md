# Graph service cold start: lease fold, pin measurement, unbounded segment count (2026-12-19, g1-server)

## What the previous note got right and wrong (`graph-source-served-stall.md`)
- Right: the cold start is long, nothing writes a line while it runs, the CAS lease segments `~/.cache/semio/cas/v1/x` (416 files, 3.2 GB, 8 MB each, up to 7 h old) were never compacted.
- Not proven: that the boot *folds* them. `lsof` snapshots of the old process (pid 37631) showed no `x/*.jsonl` descriptor at the time of this ticket; the only reachable folder readers are `reclaimCasObjectsV1` (called by the remote cache store's collection), the collector and the holders census. The chain that holds the start: `repo service host run` (`⌨️command/🌐️host/🟦️.ts` `withHostedRemoteCacheV1`) awaits `startHostedRemoteCacheV1` before `runHostForegroundV1` listens; that awaits `RemoteCacheStoreV1.open`, whose default `startupScan` is `await` (restore pins, scan, collect, snapshot). The sidecar cache already opens `background`.

## Evidence (bun `--cpu-prof` of `startHostedRemoteCacheV1` alone, `🗑️generated/lcf/hosted-cache-start-probe.ts`)
- 63 s of a 63 s window were spent in `RemoteCacheStoreV1.writePins` -> `blobSize` -> `stat`: `restorePins` re-pins the 5.9 MB `.retention/pinned.json` (about 90 000 digests) of the predecessor and measured them **one `await stat` after the other**. At load 50 to 80 on 10 cores each await costs milliseconds, so one open took 11 minutes (probe wall 11:00, 207 s user) on this host, every promotion.
- After that `collect` -> `reclaimCasObjectsV1` read the lease log eagerly (line 13 of the reclaimer, before looking at a single candidate) and opened ledger shard views (`v1/l`, 294 267 segment files, 451 MB; `lsof` of the live service read `l/13/*.jsonl`).

## Fix (code)
1. Lease log stays bounded (`🗄️cas/📌️pins/🟦️.ts`, schema `LeaseSegmentEnd` in `🗄️cas/🧬️schema/🔣️.json`):
   - A writer that rotates a segment writes the end marker `<segment>.jsonl.end` `{version,size,until,lines}` (latest expiry, line count). The rotation state is switched before the marker is awaited (no second rotation by a concurrent append).
   - The fold (`readCasTransientsV1`) skips, without reading a line, a not yet folded segment that has a marker at exactly its current size with `until + 60 s <= now`, and one nobody wrote to for four transient leases plus the margin (a lease runs at most four leases from its append). A segment that grew after its marker is read as before.
   - `compactCasTransientsV1` removes such segments unread (marker or modification time), reads only idle segments (two leases), rewrites them to the lines in force, gives them a marker, reads in slices and at most `maxReads` segments per call.
   - `casEnforceTickV1` (the host cache upkeep every service and cache server runs) calls the compaction at the start of every tick, at most once per `sweepEveryMs` per root, `LEASE_COMPACTION_READS_V1 = 4` segments read per tick, independent of whether a collection ever completes (it did not: the collector only compacts at the end of a full pass).
   - `reclaimCasObjectsV1` reads the leases lazily (first candidate that survived the pin/held/link checks), not at call.
2. Start no longer waits for the walk of the store (`🌐️remote-cache/💾️store/🟦️.ts`, `🌐️remote-cache/🏠️hosted/🟦️.ts`):
   - `writePins` measures unmeasured blobs 64 at a time (`remoteCacheWidthV1(64, fileBudget)`), one slice yield per batch.
   - The hosted endpoint opens with `startupScan: "background"` like the sidecar cache: the service listens once the predecessor's pins are held again; scan and collection run behind it.
3. One-off compaction of the live root with the same function (`compact-lease-segments.ts`): 416 -> 64 segments, 3.2 GB -> 502 MB in 5.3 s (it then only holds the last lease window).

## Tests (schema first, json vectors + independent oracle)
- `🗄️cas/📌️pins/🧪️leases/🪣️segments/` (`🔣️.json` 12 seeded segment sets with ages, lines and marker state `none|exact|stale`, `🐍️.py` independent Python model of "which segments survive, which leases are in force", `🟦️.ts`): the compaction keeps exactly the segments of the model, the leases in force are identical before and after, ended segments are not folded; plus a writer-rotation test (markers, unread removal, counted lines) and a test that a grown segment and a four-lease-old segment are handled by size/age.
- `🌐️remote-cache/💾️store/🧪️tests/🏎️restore-width/`: persisted pins are measured concurrently and never beyond 64.
- Existing: `🗄️cas/🧪️tests` (76 of 77 pass; one workspace-closure/dry-run test was already failing on the `g` partition mount), `🗄️cas/📌️pins/🧪️leases`, guard and holders tests, remote-cache store `handover`: pass. One `📌️pins/🧪️tests` test (`legacy.json` pin without start time) fails and does not touch the changed code.

## Measurements
- Hosted endpoint start (probe, same host, load 50 to 80): 11:00 before, 6.2 s after.
- `repo run @semio-tech/semio-tech-play:build --dry-run`: dry-2 (previous agent) never finished (killed at 37 min, still `source.served`). dry-4 on the promoted fix (promotion `0451b8d16168`+ this change, doctor run 20261219T094225Z-82705-lxpvxm; output `🗑️generated/lcf/dry-4.txt`, may still be running): the service passed `graph.host.connect` after about 9 min (one `access-denied` launchd restart at 10:54 included) and was in `graph.host.plan` at 10:57, then waited for host capacity ("not enough free memory", 9 grants, 6 queued; warden holding workers, swap-churn) at load 80. The 45-task listing is NOT verified and the < 2 min target is NOT met on this overloaded host; the two measured fixes are the hosted endpoint start (11:00 -> 6 s) and the bounded lease log.

## Remaining (evidence, not fixed here)
- The host was at load 80 (10 cores; `repo cache gc --reclaim=42016995737` at 68 percent of a core, a replica run, other builds): the starting service got 3 to 7 percent of a core (23 s CPU in 6 min). With the hosted-cache stall gone, `lsof` of the starting service shows it walking toolchain trees under `.cache/b/t/m/{python,native/go,native/cmake}` (the tools/mount observation of the resident watcher, `withRepositoryResidentWatcherV1`); that is a different reader of the same shape (whole-tree walk at start) and needs its own ticket.
- The access ledger `v1/l` (294 267 segment files, 451 MB) has the same disease as the lease log: it is only compacted at the end of a completed collection. A bounded per-tick compaction of a few shards (like the lease one) is the next step; `compactCasShardV1` exists.
- A different implementation tag per promotion still forces a cold start per promotion.
