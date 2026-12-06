# Inode watermarks for the disk warden (dec05)

Root: `Cargo ... No space left on device` with ~98 GB free = inode exhaustion (ext4, 5.97M inodes). The watermark judged bytes only.

## Design
- Statfs: `readFreeSpaceV1` (free-space package, already carries `freeInodes`/`totalInodes`, `null` on NTFS/APFS/btrfs/shares) is the source; no contract extension needed. No inode table = unlimited = never short.
- Policy `inodes` (policy JSON + schema): hard = min(max(60000, 2% of total), 10% of total), soft = 2x hard, hysteresis = 50% of hard, heavy need 40000 files, reclaim areas `unit-cache,cargo-store`, reclaim bytes soft 10 GiB / hard 20 GiB, environment `SEMIO_DISK_PRESSURE=inodes`. On this host: hard 119,440, soft 238,880, heavy waits below 159,440 free inodes.
- Level = worse of byte level and inode level; `decideDiskWatermarkV1` returns `driver` ("bytes"|"inodes"); an inode-hard level also escalates a running soft reclaim.
- Heavy admission (`awaitDiskWatermarkV1`): waits while free inodes < hard + heavyNeedFiles, with en/de line "waiting for inodes".
- State/status: `driver`, `volume.totalFiles/freeFiles`, `thresholds.softFiles/hardFiles`, status line `statusInodes` (en/de).
- Reclaim: `diskWatermarkReclaimV1(..., "inodes")` -> `cache gc --reclaim=N --area=unit-cache,cargo-store` plus env `SEMIO_DISK_PRESSURE=inodes`; start line `startedInodes`.

## Gaps closed (round 2)
- Explicit reclaim input, no env hack: `repo cache gc --resource=bytes|inodes` (declared in `🏗️build/⚙️operations/🔣️catalog.json`: flag, remote argument pattern, synopsis; help snapshot rows regenerated). With `--resource=inodes`, `--reclaim=<n>` counts file slots (plain integer). The unread `SEMIO_DISK_PRESSURE` env and `reclaimBytes`/`environment*` policy keys are gone; policy now has `minimumReclaimFiles` and `usefulFiles`, and `source-snapshots` joined the inode areas.
- Ranking by file count: `CacheUnitV1.files` (from the tree walk entries) and `planCacheInodePressureV1` (ledger `🟦️.ts`): after the age/budget rules, eligible units (not held, quiet, not in a pinned or held target, with a file count) are taken most-files-first, ties oldest, area id, name, until the goal is met. `collectCacheV1` takes `reclaimFiles`.
- Snapshot lanes under inode pressure: `snapshotPruneInodesV1` + `SnapshotPruneOptionsV1.inodes` (snapshot `🟦️.ts`): idle lanes oldest first, never `main`, never a lane under a live lease, only lanes quiet for the area's `quietMs`, until free inodes reach the target. `repo cache gc --resource=inodes` runs it (`pruneSnapshotLanesForInodesV1` in the cache-gc command) with target = free now + `--reclaim`.
- Outcome in inodes: the controller measures `freeFiles` before/after; `last.freedFiles` is published (schema `State.last.freedFiles`), the status line says "freed N file slots", and the run is `reclaimed` at `usefulFiles` (20,000) freed, no longer judged by bytes.
- Remaining: no machine-file override of inode marks; an inode run that frees fewer than `usefulFiles` still cools down like a futile byte run.

## Tests
`🧪️tests/🟦️.ts` (disk-watermark: marks/levels vs Python oracle, worse-of level, reclaim arguments, controller outcome by freed inodes, lane-sized admission wait), ledger `🧪️tests/🟦️.ts` + `🧫️fixtures/📇️inode-ranking.json` + `🐍️oracle/📇️inode-ranking.py` (ranking vs independent Python), snapshot `🧪️tests/🔒️lane-in-use/🟦️.ts` + `inode-pressure.vectors.json` (prune under inode pressure vs SQLite model).

## Files (under 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/)
`🔣️.json`, `🧬️schema/🔣️.json`, `🟦️.ts`, `🎛️controller/🟦️.ts`, `🔌️real/🟦️.ts` (`measureDiskPartitionFactsV1`), tests: `🧪️tests/🟦️.ts`, `🧪️tests/🧫️fixtures/📇️inodes.json`, `🧪️tests/🐍️oracle/📇️inodes.py`.

## Snapshot lane clones (coordinator addendum)
- Lanes are created in `🏗️build/📸️snapshot/🟦️.ts` (`snapshotSeedV1`, clone of the newest donor lane) and `📸️snapshot/⏩️advance/🟦️.ts` (clone of the base into a lane); `snapshotRunV1` picks lane names `repo`, `repo-2`, ... via `snapshotTakeLaneV1`.
- New seam `SnapshotPortsV1.admit(files)` is called before both clones with the manifest file count (about 183k); default wiring is `waitForSnapshotLaneInodesV1` (`🌡️host-capacity/💽️disk/🟦️.ts`), which waits (en/de inode line) while free inodes < hard inode mark + files. `awaitDiskWatermarkV1` got `needFiles`. Without warden state it passes (same as bytes).
- Retirement: yes, idle lanes are retired by `snapshotPruneV1` (snapshot `🟦️.ts`): lanes older than `storage.keepHours` (24, `📸️snapshot/🔣️.json`), surplus above `storage.maximumLanes` (8), or under byte pressure (`snapshotPruneBackingV1`, only for a constrained backing device). Called from `repo cache gc` (`🧹️cache-gc/⌨️command/🟦️.ts`, `retireIdle`). Gap: no inode-pressure trigger, and 3 lanes x ~0.18M inodes stay within the 8-lane/24h limits; a lower `maximumLanes` or an inode-pressure clause in `due()` is the follow-up. Nothing deleted by me.
