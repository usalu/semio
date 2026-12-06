ready to land: CS1 (1 stage, 6 files + 1 new test, precheck OK, queued); the 10 GiB of stale cas/l overlays are already deleted (10:49, 12/05)

# CS1: where did the gc's 35.84 GiB go

## Answers
1. **Root walked**: the right one. `v1/o` of `~/.cache/semio/cas` = volume disk48s1 (83 GiB). 132,599 scanned entries match the 138,205 files there now. No other store is involved.
2. **Clones**: no. Logical size of the 138,205 objects is 61.6 GiB; volume used 73 GiB = 62 GiB objects + 10 GiB `l` + small; no link count above 1 in `o`. Unlinks released real blocks.
3. **Refill**: yes. The gc ran about 08:10 to 09:20 (not 09:50; the log mtime is 09:20, the 09:50 figure is the guard row at 09:52). Birth times (stat %B) of the files in `o` now: 88,671 objects / 41.8 GiB were born after 08:10, in 10-minute buckets 08:30 to 09:20 (5, 10, 3, 11, 11 GiB). Samples are cargo rlib archives (`!<arch>`): unit-cache writes of the fleet builds, written as fast as the gc unlinked. Only 146 were born after 09:20 and 137 after 09:25. So 36 GiB out, 42 GiB in: net zero, free space stayed 10.1 GiB (guard rows: free 10,060 MiB at 07:11, 10,084 at 08:20, 10,140 at 09:52). The store grows until the hard reserve (10.6 GB, "the store never grows into it"), so free space on this volume sits at the reserve whenever the store is at its cap. Since 09:52 the role file `v1/r/cache-host.json` exists and the cap is 60 GiB (guard row 10:12: cap 64,424,509,440, used 66.1 GB measured); 60 GiB + 10.6 GB reserve leaves about 12 GiB for everything else on an 83 GiB volume, which is less than the 16 GiB `repo stage cargo` needs whenever the store is at cap. That is a policy decision (cache-host role floor 72 GiB clipped by the budget cap), not staged here.
4. **Accounting**: `freedBytes` is the logical size of the unlinked files; the per-file unlink is real (no clone sharing found) but the number says nothing about what the volume gained when writers refill meanwhile, or when blocks are shared. The census written at the end (61,354 objects, 26.9 GB) also ignores what was stored during the run; `usage.json` measured 66.1 GB at 10:10. Fixed in the stage (below).

## The l directories (10 GiB, 11/30)
- Owner in code: the source snapshot (`build/📸️snapshot`): `snapshotBaseV1` puts `<overlay parent>/<hash of the live root>/s/<lane>` (+ `<lane>.manifest.json`) below `landOverlayBaseV1`, which is `<store root>/l` when the process was started with `SEMIO_LAND_VOLUME`. 3f08 and e0d1 were 5.1 GiB lane snapshots (`s/main/🧰️framework`, manifest `open:true`, `entries:{}`); 4e4f and 6e97 were empty `s` folders.
- Never retired: `snapshotPruneOrphansV1` only runs at the end of a snapshot run on the same parent (line 860), `snapshotRetireBaseV1` only on land overlay disposal; the disk writers `land-overlays` and `land-overlays-cas` skip the name `s` (`remoteCleanProtectedNameV1`), so nothing ever retired them once the volume pin stopped being used.
- Proof of no use (10:18): `mount` and `hdiutil info` list nothing under cas/l; `lsof +D` on each of the four directories empty; the only running batch, B094316 (pid 12097, START 09:43, no END), runs with `SEMIO_LAND_CACHE=/Users/ueli/.l-H403`, no `SEMIO_LAND_VOLUME`, no open file under cas/l; no train.log line names them; newest mtime in the tree 11/30 15:53.
- Deleted one directory at a time by literal path: 4e4f, 6e97, e0d1, 3f08. `cas/l` is now empty.

## Measurements (df -k of /Users/ueli/.cache/semio/cas)
| moment | avail |
|---|---|
| before (10:18) | 10,368,800 KiB (9.9 GiB) |
| after 4e4f + 6e97 | 10,368,796 KiB |
| after e0d1 | 15,430,408 KiB (14.7 GiB), +4.8 GiB |
| after 3f08 | 20,571,692 KiB (19.6 GiB), +5.0 GiB, total +9.7 GiB |
| 10:34 (refill) | 16,428,836 KiB (15.7 GiB): 10,485 new objects since 10:20, writers resumed |
`repo cache cas status --json` at 10:25: free 20.7 GB, role cache-host, used fraction 0.766. Free space will drift back toward the reserve while the store is below its 60 GiB cap and builds write; run `repo stage cargo` soon or lower the cache-host cap.

## Stage (/Users/ueli/semio-wave-sp/1204/CS1/a, queued as `CS1 /Users/ueli/semio-wave-sp/1204/CS1/a`, no `after`)
- `🗄️cas/🧹️collector/🟦️.ts`: `collectCasV1` now wraps the unchanged collector, measures every distinct volume (store root and declared areas, keyed by device) with `readFreeSpaceV1` (statfs) before and after, and returns `volumes:[{directory,device,freeBeforeBytes,freeAfterBytes,freeDeltaBytes}]` (signed, so a refill shows as a negative or small delta); no volumes for a dry run or a locked result; the formatter appends the measured line to the unreferenced and the full report. `freedBytes` stays the logical size.
- `🗄️cas/🧬️schema/🔣️.json`: message `volumeRelease` en and de.
- `📸️snapshot/🟦️.ts`: `snapshotPruneOrphansV1` takes `{dryRun,measure}` and returns `{name,bytes}` rows (no callers beyond the test and the run end).
- `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts`: `land-overlays` and `land-overlays-cas` retire orphaned snapshot folders first, bytes counted in the writer's freed total (dry run counts only), so `repo cache gc` and the disk gate reclaim them.
- Tests: new case in `🗄️cas/🧪️tests/🟦️.ts` (injected statfs rows, signed delta, en/de text, dry run, default reader vs Python `os.statvfs` within 512 MiB), extended `📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts`, new `🧹️disk-recovery/🧪️tests/🗺️land-snapshots/🟦️.ts` (bytes equal Python `st_blocks*512` walk; live root kept; dry run removes nothing).
- Red then green: writer test red (Expected 81920, Received 0) on the base writer; cas test red on the base collector; green on the stage. Direct bun with `--timeout 120000` and the pinned Python, nice 15: orphans + land-snapshots 2 pass; cas test file + partition tests 78 pass; one load flake ("a fresh guard reuses a recent matching automatic over-cap collection", spawns a child) failed once in the full file and passes alone twice, also on the base collector.
- Stage-restricted tsc over the six files: no error in the touched files after fixing the test's `collect!({needBytes:0,signal})`; the 35 remaining errors are in other modules (unresolved `@semio-tech/*` from the overlay) and the same with or without the stage.
- Precheck: `CS1 OK` (title 194 chars). Overlay: a private APFS clone of 🧰️framework in ~/.l-CS1 (realpath checked, no live file written, live bases re-hashed equal to the stage bases), deleted at the end; no mount was ever made.

## Not done
- No change to the cache-host cap or the reserve (policy). No store rewrite of the census (it is recomputed by the next full scan).
