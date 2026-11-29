READY: SP/H216/stage (after SP/H202/stage-image-need, SP/H206/stage-image-refusal; typecheck proven on g1-m15 (macOS worker) with the whole series live + H202 + H206 + H216: 1 pass 0 fail, 59.6 s, budget table restored byte-identical; gate check pending (train); land after H206)

# H216: a fixed directory image born below its declared need raises itself between stages (Linux, Windows)
SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad. Stage: SP/H216/stage, `"after": ["stage-image-need","stage-image-refusal"]` (bases of the files H206 already changed are the hashes of the H206 tree files, so it checks and lands only after H206). Nothing live was edited; nothing ran on the coordinator except python staging scripts.

## 1. What the code says (the premise of the design)
- A directory partition (`native-build/💾️storage/📁️directory`) is: anchor `fixed.dir` (`{filesystemBytes,maximumPhysicalBytes,underlying,caseFold?}`), volume `v`, attached root `m`, receipt `image.json` (`{version,mountDirectory,platform,dev,ino,size,filesystemBytes,maximumPhysicalBytes}` where dev/ino/size are those of the ANCHOR FILE, written at birth by `publishFixedPersistentReceipt`).
- The anchor bounds only a logical cap: `createNativeDirectoryMeterV1` charges every admission against `maximumPhysicalBytes`, the geometry reports `declared - used` as space, `requireFixedDirectoryAnchorV1` demands `anchor == options` at open. No byte of content depends on the cap, so **content never has to move to raise it**; only anchor and receipt change. (Consequence: the "re-birth that drops reproducible cache" branch is not needed for a healthy partition and is not implemented; see "not covered" for a damaged one.)
- Capacity semantics: the capacity a partition is "born at" is `maximumPhysicalBytes` (the receipt value `pinnedCapacityV1` reads), `filesystemBytes = capacity - 1 MiB`, as the macOS grow (`target = capacity - MiB`). **Bug found in the H206 stage**: its `smallImagesV1` compared the anchor's `filesystemBytes` with the need, so a partition born exactly at its need (`hostShareCapacityV1` never goes below need) has `filesystemBytes = need - 1 MiB` and would be refused as small FOREVER, also right after a re-birth; its test avoided the edge by using need + 1 GiB. This stage compares the capacity (`maximumPhysicalBytes`) and has the boundary rows (capacity == need is enough, one byte below is small). If this stage is not landed with H206, H206 alone parks a correctly sized partition born at its need.
- The quiesce is the exclusive resource lease `native-fixed-image:<directory>` (`tryImageLeaseV1`, tried once, as the macOS grow and retire do): every opener holds it shared for its lifetime, so a live holder (the lease store's owner records, not "recent use") answers `busy` and nothing changes. Holder liveness is the lease store's, inherited, not re-proved here.

## 2. Decision (grow / refuse; re-birth is not needed)
`directoryGrowDecisionV1` (pure, in the doctor storage probe next to `imageGrowPlanV1`):
- need <= 0 or capacity >= need: `none`.
- target = `hostShareCapacityV1(declared, hostSharePercent, hostFree, need)` (what a NEW image of this host would be born with: declared cut to the host share, never below the need, never above the declaration, so the repository budget stays valid).
- target <= capacity (need above the declaration): `small`/`declared`.
- host free < target - bytes already inside (what the partition may still add): `small`/`host-short` (unknown host free space is not short, as on macOS). This is the typed `image-small` refusal of H206 (the grow row `skipped/small` that `readyImageSmallFindingV1` maps), text updated: it no longer says "must be reset by hand", it says the image grows by itself between stages as soon as the host has room.
- else `grow(target)`.
A held lease (live holder) is not a decision input: it is a row `skipped/held` (macOS parity: the stage is not parked, the heal looks again after `healRetryMilliseconds`). Used bytes are measured fresh and cancellably (`nativeDirectoryUsageV1(...).fresh(signal)`), only when the partition is small.

## 3. The transition (`📁️directory/📈️grow/🟦️.ts`, new) and how each crash point recovers
Effects go through one seam `NativeDirectoryGrowFilesV1` (create = exclusive + fsync, stat, read, rename, remove, flush); real implementation: `openSync(wx, O_NOFOLLOW)` + `fsync`, `renameSync` (rename(2) on POSIX; libuv `MoveFileExW` with replace-existing on Windows), directory flush through the platform port (`fsync` on POSIX, `FlushFileBuffers` on Windows, the same port the swap uses). The anchor is the single commit point; the receipt is DERIVED from the anchor (old receipt with dev/ino/size of the new anchor file and its two sizes), never an independent truth.

Steps of `growNativeDirectoryV1(directory, capacity)` (progress 0..4 of 4, signal honored before the commit only):
1. recover any earlier interruption; observe anchor + receipt (must be consistent, else refuse `damaged`); validate the target (larger, whole MiB, anchor bounds).
2. create `fixed.dir.next` (new anchor, `underlying` and `caseFold` copied, fsync).  [progress 1, abort check]
3. rename `fixed.dir.next` over `fixed.dir`, flush the directory.  **commit**  [progress 2]
4. create `image.json.next` (derived receipt, fsync), rename over `image.json`, flush.  [progress 3, 4]

| crash before / during | state on disk | recovery (`recoverNativeDirectoryGrowV1`, under the lease) |
|---|---|---|
| step 1, or before the create of 2 | old anchor, old receipt, no stray | `clean`: old valid state stands |
| create of 2 (torn or complete `fixed.dir.next`) | old/old + stray anchor | stray removed (never trusted): `rolled-back`, old valid state |
| rename of 3 (before it took effect) | same as above | same |
| rename of 3 took effect, flush not done / before create of 4 | NEW anchor, OLD receipt (receipt "behind": smaller capacity, same placeholder) | receipt derived from the anchor and written (`image.json.next` + rename + flush): `completed`, new valid state |
| create of 4 (torn or complete `image.json.next`) | new anchor, old receipt + stray receipt | stray removed, receipt rewritten: `completed` |
| rename of 4 took effect, flush not done | new/new | `clean` (a lost flush that reorders to "receipt new, anchor old" cannot occur: the anchor rename was flushed first) |
| crash INSIDE recovery | any of the above | every recovery step is idempotent: run again |
| anything else (receipt describes another file, is larger than the anchor, another placeholder, missing) | refused `damaged` (en/de), nothing changed | not a growth interruption: not touched |
After a failure after the commit the grower attempts one recovery itself before it rethrows; cancellation after the commit is ignored on purpose (a committed anchor with a stale receipt makes every opener fail until recovered). Between the anchor rename and the receipt rename an opener would fail closed ("Exact directory partition anchor required"), never read a wrong capacity; no opener can be there (lease).

## 4. What changed (stage SP/H216/stage: 9 modified files, 2 new files)
New:
- `📁️directory/📈️grow/🟦️.ts`: `growNativeDirectoryV1`, `recoverNativeDirectoryGrowV1`, `nativeDirectoryGrowPendingV1`, `createNativeDirectoryGrowFilesV1`, `NATIVE_DIRECTORY_GROW_V1`.
- `📁️directory/📈️grow/🧪️tests/🟦️.ts`: the mechanism tests.
Modified (bases = H206 tree unless noted):
- `📁️directory/🧬️schema/🔣️.json` (base live): definition `Growth` (staging names, unit, progress steps, outcomes, bilingual refusals).
- `🍎️image/📈️grow/🧬️schema/🔣️.json`: `small` text (en/de), new `recoveredForward`, `recoveredBack`.
- `🩺️doctor/🔎️probes/💾️storage/🟦️.ts`: `growImagesV1` outside macOS now runs `growDirectoryImagesV1` (decision, lease, recovery, grow, rows; world seam `DirectoryGrowWorldV1` for host free space, bytes inside, lease, effects); `smallImagesV1`/`anchoredBytesV1`/`imageSmallPlanV1` (H206) removed in favour of the decision; `repairGrow` exported with the world and no longer answers "not applicable" off macOS.
- `🩺️doctor/🧪️tests/💾️small-image/{🔣️.json,🐍️.py,🟦️.ts}` (H206 files, rewritten): decision table (15 rows), independent oracle, 6 pass-behaviour tests.
- `🩺️doctor/🧪️tests/🔎️probes/🟦️.ts` (base live): the test that encoded "other platforms have no image to grow" now asserts `nothing`.
- `🚦️ready/🧪️tests/🖼️image-guard/🟦️.ts` and `🚦️ready/🖼️image-guard/🟦️.ts` (H206 files): the refusal text assertion follows the new `small` text; one docstring.
Ready sidecar logic is unchanged: the heal already maps `skipped/small` rows to the typed `image-small` refusal; a grown row simply is no finding, so the stage starts at once.

## 5. Effect on the two machines (read before landing)
- g1-m04 `tools` (1.5 GiB capacity, need 6 GiB from H202, host free ~30 GB, tools used ~61 MB): target = max(10 % host share ~ 3 GB, need) = 6 GiB; room (30 GB >= 6 GiB - 61 MB): the next ready heal before the `tools` stage raises it to 6 GiB with its content kept. No manual reset.
- g1-m05 `tools` same. `dependencies` 24 GiB < need 29.5 GiB: grows to the host share (20 % of free, at least the need, at most 32 GiB) when the host has the room for the difference; otherwise the typed refusal names image, size, need and host free (not parked today).
- Hosts that are large enough: no row, nothing read beyond two small files per partition and no lease taken.

## 6. Proof
Tests ran on workers through the production test-file remote port (overlay T/🧰️scripts/H216/proof, stage chain H202 stage-image-need + H206 stage-image-refusal + H216 stage, slot taken, deleted afterwards). The port reaches macOS workers only; the `linux` and `win32` paths ran through injected platform ports (flush port kinds `exchange` / `journaled`, platform labels in receipts and doctor ports, real files in a temp root).
- g1-m07: `📁️directory/📈️grow/🧪️tests/🟦️.ts` 8 pass 0 fail (grow, real-port end to end, every effect failed in turn x2 platforms, recovery crashed at every effect, torn staging files, cancellation before/after the commit, refused targets, refused pairs).
- g1-m07: `📁️directory/🧪️tests/🟦️.ts` 19 pass 0 fail (existing directory tests: the schema addition breaks nothing).
- g1-m07: `🩺️doctor/🧪️tests/💾️small-image/🟦️.ts` 7 pass 0 fail (decision == table == Python oracle; grow with content intact, dry run, held, no room named small in both languages, repair bytes, cancel, crash recovery forward and back; linux and win32).
- g1-m07: grow `🍎️image/📈️grow/🧪️tests/🟦️.ts` 7 pass 0 fail (every message, the three new/changed included, renders in both languages); ready `🖼️image-guard` 9 pass 0 fail; ready `💽️disk-recovery` 12 pass 0 fail.
- g1-m15 (second run, after the probes test was updated): doctor `🔎️probes/🟦️.ts` 24 pass 2 fail: the two failures are the pre-existing ones H206 recorded ("capacity: grants ... gate directory", "storage: the shard images ... `lifecycle.resize` is not a function"); the first run on g1-m07 additionally failed `storage-grow: other platforms have no image to grow and say so`, which is the old behaviour and was updated in this stage (it passes now).
- Typecheck: real land typecheck window (`T/🧰️scripts/H216/tc.sh`: proof slot + budget-table mutex, cumulative live + stage-image-need + stage-image-refusal + this stage) on g1-m15 (macOS): 1 pass 0 fail, 59.6 s; the live file-budgets table was restored byte-identical (`budget-restored-identical`), mutex and slot removed. Not typechecked on a Linux or Windows worker (the port reaches macOS only).
- Mutation control (g1-m03): with `recoverNativeDirectoryGrowV1` no longer writing the receipt of a committed anchor, the mechanism tests fail 3 of 8 (every-effect crash test, recovery crash test, torn-receipt test); with the real module they pass 8 of 8.

## 7. Not covered / what only a run on g1-m04 / g1-m05 would prove
- NO test file ran on a Linux or Windows worker. Never proven there: real `rename` replacing an existing file on NTFS (libuv `MoveFileExW` replace-existing, atomic under crash), real `FlushFileBuffers` on a directory handle after the renames, `fsync` on ext4/btrfs/ZFS-less Steam Deck filesystem of m04, `statfs`/`GetDiskFreeSpaceExW` host free space feeding the decision, the real exclusive lease on a live partition with a live holder, the real fresh usage measurement of a 24 GiB tree on m05 (bounded and cancellable, but its time there is unknown), and the first real open of the grown partition by the `tools`/`dependencies` stage (the capacity is read from the receipt by `pinnedCapacityV1`, the anchor by `requireFixedDirectoryAnchorV1`; both derive from the same numbers, shown only through the real files of this stage's tests, not through `openNativeFixedPlatformV1`).
- The crash points are simulated by failing the seam at every effect ("process dies, every later effect fails"); an actual power cut (page cache, directory entry reordering) was not exercised; the design relies on file fsync before the renames and a directory flush after each.
- Other persisted records that name the old anchor inode (per-process maintenance grants, mapping lease records keyed on `[dev, ino, size]`) are not touched; they are per open and cannot exist while the exclusive lease is held, but no test opens the partition before and after.
- A damaged partition (anchor or receipt unreadable, or disagreeing beyond an interrupted growth) is refused untouched and stays refused; the content-dropping re-birth for a damaged partition (retire request + fresh birth, content declared reproducible) is NOT implemented here: it needs the retirement machinery (`retireNativeDirectoryImageStorageV1` with the expected image identity under the lease and a fresh birth) that cannot be proven without a Linux/Windows worker.
- A held partition (live holder) is not parked: the stage may start in the small image and fail with the storage error until the next heal (10 min); macOS parity, not changed.
- `ready/🟦️.ts` docstrings (lines ~316, 318) still say "cannot grow in place": comment-only, left to avoid a base conflict on that 1661-line hot file.
- `repo land check`, the other suites of the touched folders, anything on the coordinator: never ran.
