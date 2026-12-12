# Lane shard images: no lane in the home image, resumable relayout (2026-12-08)

Library = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, pool = `library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool`.

## Why lanes ended up in the home image

`enterLaneV1` creates the lane directory. `ensureLaneImageV1` ran before it, but every refusal or failure of the birth (`host-free`, budget, commitment) returned `refused`/`failed` and the pool entered the lane anyway: the lane was then born in the 40 GiB home image, which cannot grow past 2^35 B and is never left (files present, so no mount over them). With 35 to 47 GiB host free, a 16 GiB want was refused for most births.

## Why relayouts end with an orphaned aside

Cause found in the code (`relayoutRepositoryPartitionV1`): the lane is renamed to `u/l/.relayout-<id>`, the shard is born and mounted at the (now empty) lane path, then files are copied back one by one. Any end of that run (cancel through `check()`, SIGTERM of the maintenance process, ENOSPC of `copyFileSync`, crash) leaves the aside. Only the whole-partition maintenance relayout ever resumed an aside. The next lane acquisition saw a live shard record (or no files) and happily mounted/created an EMPTY lane and rebuilt it from scratch, leaving the aside orphaned for the 1 h leftover collector (that is the `p32aa1b` 7.0 GiB case: lane 0 B, aside 7 GiB). Additionally the copy was not atomic (`copyFileSync` straight onto the target name; a kill left a truncated file that a later overwrite had to repair) and ENOSPC was a plain throw, not the clean "space" stop.

## Design

Schema first: `pool/📍️placement/🔣️.json` (policy) with `🧬️schema/🔣️.json`; all decisions are pure functions in `pool/📍️placement/🟦️.ts`, language-agnostic fixtures and an independent Python oracle.

1. **Birth, never home.** `laneBirthCapacityV1` cuts the wanted capacity (sized from the learned lane growth by the existing `nativeImageLaneSizingV1`/peaks) to the host: `min(free - host keep, free * hostFreeReservePercent / 100)`, aligned; below the smallest birth (`minimumBirthBytes` 4 GiB, or the want when smaller) it is `short`. `ensureLaneImageCoreV1` births the cut image (a smaller image grows later by the existing grow path). `laneBirthVerdictV1`: a FRESH lane whose image was refused/failed is `wait` (bilingual progress line `birthWaiting`, polling in the pool and product acquisition) up to `birthWaitMilliseconds` (30 min), then `fail` (ENOSPC-coded error); it never enters the home image. Lanes with files, platforms/rules without images (`off`) enter as before.
2. **Resumable, atomic relayout.**
   - New dependency-free module `budget/🧩️images/🚚️move/🟦️.ts` (`moveRelayoutTreeV1`, space error, aside prefix, `relayoutTreeBytesV1`); the partition relayout uses it too. Each file is copied to `<name>.relayout-part`, renamed into place, and the source removed only afterwards; a target with the source's size counts as done (crash between rename and removal); ENOSPC and the reserve both end as `RepositoryRelayoutSpaceErrorV1` with every unmoved file still in the aside.
   - `resumeLaneRelayoutV1` (pool image module), called at the start of `ensureLaneImageV1` (so for every acquisition of the lane, pool, product and recovery growth, while the caller holds the lane claim): `laneAsideActionV1` decides `complete` (image born/mounted sized for the aside's bytes, files moved in, `completed` line) or `restore` (no image can be made: aside renamed back to the lane directory, `restored` line). No room to finish: outcome `pending`, the lane is NOT entered (pool: lane marked unavailable via ENOSPC code; a lane never rebuilds from scratch over an aside).
   - The leftover collector no longer deletes asides on every pass: in `collectGarbageSingleFlightV1` the call is `satisfied: need<=0 || ...`, so asides (resumable data) are collected only under real space need.
3. **Relocation of idle home lanes.** `relocateIdleHomeLanesV1` + `laneRelocationPickV1`: lanes with no live marker, no claim, no queued ledger reservation of their workspace (`queuedWorkspaceKeysV1`), no aside, idle >= 10 min and >= 1 GiB (recorded size), largest first, at most 1 per pass, and only while the host has room for the lane's bytes + 15 % beyond the keep (the home image gives no block back, so the move adds to host use). Each lane: claim, ONE atomic rename to its aside, then `resumeLaneRelayoutV1` (so a crash at any point is the case above). Started in the background by every pool/product acquisition (`relocateIdleHomeLanesInBackgroundV1`, one run per process, cancelled by the command's signal, bilingual lines).
4. **Ledger/headroom by actual image.** `laneDiskImageV1` (pure) keys a command to the image of the lane it will take: most recently used idle lane of its workspace -> `rust/<id>` (shard) or `rust` (still in home); no idle lane (a new one will be born) -> pseudo image `host` (host volume facts, `hostDiskImageFactsV1`). `predictLaneDiskImageV1` (`📍️placement/🔌️real`) reads the real lanes and the shard ledger; `decide` of host-capacity passes it as `image` to `openBuildDiskQueueV1` and, through `BuildDiskPortsV1.image`, to `awaitDiskWatermarkV1` (which already judged `rust/<id>` facts per shard). Host headroom stays global because `awaitDiskWatermarkV1` always checks the host volume; one lane filling its shard no longer blocks others. Failure of the prediction falls back to `rust`.
5. **Shard collected with its lane.** `retireIdleLaneImagesV1` already retired shards of gone lanes at acquisition; `applyGcYieldingV1` now also runs it right after lanes are removed.

## Files

New: `pool/📍️placement/{🟦️.ts,🔣️.json,🧬️schema/🔣️.json,🔌️real/🟦️.ts,🧪️tests/{🟦️.ts,🐍️oracle/🐍️.py,🧫️fixtures/🔣️.json}}`, `budget/🧩️images/🚚️move/🟦️.ts`.
Changed: `pool/🧩️image/🟦️.ts` (resume, relocate, birth cut, `pending`), `pool/🟦️.ts`, `pool/🎯️product/🟦️.ts` (verdict, background relocation), `budget/🧩️images/🟦️.ts` (uses/re-exports the move module), `unit-cache/🧹️gc/🟦️.ts` (retire after lane removal, leftovers only under need), `library/🏗️build/🌡️host-capacity/🟦️.ts` and `💽️disk/🟦️.ts` (image per lane, host pseudo image), image tests (two expectations: a poor host now births a cut image instead of refusing; refusal only below 4 GiB).

## Tests

Placement suite (8): schema validity of policy and cases; capacity/verdict/aside/pick/image equal fixtures and the Python oracle; atomic resumable move (cancel mid-run, rerun, no part files, space stop keeps source); interrupted move completed on next `ensureLaneImageV1` (files intact, not rebuilt); restore when no image possible; pending on no room with aside whole; birth cut to host room and refusal below the minimum; relocation of an idle lane only (not live, not queued, not young). Neighbours: lane image suite, pool suites, gc, relayout-leftovers, partition images suite (see results below).

## Activation without disturbing running builds

Nothing is mounted, moved or reset by this change. Running cargo processes keep their already imported code and their lanes. On the next `repo cargo` acquisition: new lanes are born as cut shard images (or wait); the background relocation looks at idle home lanes (running lanes have live markers and are skipped; the lane of a queued command is skipped) and moves at most one per process when the host has room; existing aside leftovers are completed or restored when their lane is next taken. The home image is not shrunk; once it holds no lane it can be reset by the existing maintenance.

## Limits

- No cargo/native build or live mount was run; the macOS `hdiutil` lifecycle is exercised only through the fake lifecycle used by the existing suite.
- The ledger row keeps the predicted image even if the pool picks another lane; the component pass still keys to `rust`.

## Follow-up: home-image waiter deadlock (2026-12-08)

### Observed

Home image `rust` at 3.55 GiB free of 40 GiB (hard mark 6.25 GiB), lanes `p6d3400` (17 GiB) and `pe6c109` (8.7 GiB) still in it, host 30 GiB free. Two cargo commands waited 1800 s on `rust` for a reclaim that freed nothing; the relocation skipped their lanes because each had a queued ledger reservation of its workspace. Each command waited for room its own lane occupies.

### Cause

`laneRelocationPickV1` excluded every lane with a queued reservation, and the only relocation trigger was the background run at lane acquisition, which a command queued behind the admission never reaches. The queued exclusion was meant to protect a lane from being moved under a command that is about to take it, but relocation is claim-protected and atomic (aside + resume), so it was never needed for the lane the command itself takes. Separately, the dynamic import of the real placement module in `🌡️host-capacity/🟦️.ts` used a path that did not resolve (another agent has since corrected it to `../../`); it fell back silently to `rust`, so the lane image prediction was inactive until then.

### Design (schema first, pure + oracle)

- `laneHomeShortV1` (pure): `missing = max(0, hard + need - (free - ahead))`; short when `missing > 0`.
- `laneRelocationPickV1` gained `own` (the lane the command is about to take: only has to be unused, the queued and idle/size filters do not apply, a size of 0 counts as the minimum lane size for host room, it never counts against `maximumPerPass`) and `pressure` (the home image is short: queued lanes of other workspaces are eligible too). Own first, then others largest first, every pick must fit the host room.
- `laneOfWorkspaceV1` (pure) selects the lane a command takes; `laneDiskImageV1` uses it.
- Own-lane relief before queueing: `relieveHomeLaneV1` (`💽️disk/🟦️.ts`), called from `host-capacity/🟦️.ts` right after the lane image prediction when it says `rust`: reads the home image facts and the ledger rows on `rust`, and if `laneHomeShortV1` is short relocates the lane (`relocateOwnHomeLaneV1`: lane claim, one rename to the aside, resume into a new shard, bilingual lines, cancellable) BEFORE the row is opened, then re-predicts (`rust/<id>`), so the command is keyed and judged against its own new image and the home image no longer holds its bytes. A failure or a lane held by someone else leaves the old behaviour.
- Reclaim of the home image: `reclaimUnitStorageV1` runs `relocateIdleHomeLanesV1` with `pressure: true` as its last stage when the need is still unmet, so a reclaim on the home image also relocates idle lanes of other workspaces and queued keys (freed inside blocks raise the image's free bytes, which is what the image watermark judges).
- Not touched: the disk-reservations edit of the coordinator (a held row nests whatever image the nested command resolves); this change only changes which image is predicted before the row exists.

### Tests

Placement suite: new fixtures `pick` (own queued young small lane first, own held by another never picked, own with unknown size needs the minimum room, pressure frees queued other lanes, queued stays without pressure, own does not count against the pass limit, own too large skipped) and `home` (the live 3.55 GiB case, room enough, commands ahead, exact) against code and the independent Python oracle; real-directory test: queued young lane moved with `own` while the same lane is left alone without it, other queued lane moved only under pressure, content intact, ledger updated.

## Follow-up: `Native storage path escapes enforcing boundary` (2026-12-08)

Status: NOT reproduced; no fix made, because the evidence says the shard images are not the cause.

- `requireNativeStoragePathV1` (`🌐️platform/📋️contract/🟦️.ts:47`) is purely textual for this message: `resolve(root)` against `requireMaterializedPathV1(path)` (a `resolve` plus length and fence checks, no `realpath`), then `relative()`. A shard mount at `<root>/u/l/<id>` lies textually below `m` and is accepted by the device rule (`nativeImageShardMountPointV1`), which only produces the other message ("crosses filesystem boundary"). So a lane in a shard cannot trigger this message; one of the five checked paths (build dir, capture dir, observation output, `SEMIO_TEST_ARTIFACT_DIR`, `CARGO_HOME`) is textually outside `storage.backing.root`, or the root itself changed.
- Probes (`boundary-probe.ts`, `boundary-probe2.ts` in the ticket): `repositoryCacheBudgetV1(ws).partitions.rust.directory`, `repositoryCachePartitionRootV1` and `repositoryCompilerLayoutV1` agree textually for `/Users/ueli/Documents/semio`, `~/.l/3f08/s/repo-2` and `repo-3` (all `<ws>/.cache/b/r/m/...`). The layout dirs sit below the partition root.
- `repo run os-hub:build-dev:prototype` (log `shard-boundary-1.log`) ended differently: the target `os-hub:build-dev` reaches 1550 projects, over its 1000 budget (graph admission, not storage). `repo capacity run --memory=3000 -- repo run os-hub:dev` (`shard-boundary-2.log`) queued 25+ min in the scheduler behind a graph plan that was itself over 24 min; it was still planning when this was written, so the failing step was not reached.
- Likeliest causes outside the lane code: a caller (snapshot `~/.l/<hash>/s/repo-N` short base, or `SEMIO_TEST_ARTIFACT_DIR` / `CARGO_HOME` set from another checkout alias) passing a path that is not below the partition root of the workspace the storage reservation was issued for. The failing path is not printed by the message; it should name `path` and `root` (a one-line improvement for whoever reproduces it).
- Regression test added anyway: `📍️placement/🧪️tests/🟦️.ts` "the lanes' build paths stay inside the storage boundary ...": target/build of a home lane and of a shard lane pass `requireNativeStoragePathV1(<partition>/m, ...)`, a path outside the root is refused with the same message.

## Follow-up: a shard image filled during a link (2026-12-08)

### Cause and a measured limit

`p60b6a0` was born at the learned 16 GiB (the lane size history), the editor test run linked about 20 binaries and filled it (ENOSPC in `ld`). The protocol of this repo records that macOS refuses to resize an attached image (`status 35` / `Resource busy`; `nativeImageGrowthModeV1("darwin") = "detached"`, only Linux grows online). A watcher that grows the image while the build writes into it is therefore not possible on this platform; the points where an image CAN grow are birth and the moment nothing holds it. So the fix moves the sizing to those points and makes the ledger the source of the size.

### Design

- `laneProjectedMinimumBytesV1` (pure, `📍️placement`, schema key `projection.headroomBasisPoints` 2500): `max(minimum free required, ceil(projection * 1.25))`.
- The projection is the `projectedBytes` of the command's ledger row (history per key, learned from its solo/shared runs): `withAgentLaneV1` reads the row named by `SEMIO_DISK_RESERVATION` and passes `projectedBytes` through `acquirePooledLaneV1` to `ensureLaneImageV1`. It is used only for sizing (never enforced as free space): a new image is BORN for it (cut to the host room as before, never smaller than what fits) and an existing idle image is STRETCHED to it while nothing holds it (the existing detached grow path with the host keep, commitment budget and cap). The second run of a key therefore starts with an image sized for what the key took last time plus 25 %.
- Host accounting: `laneHostAheadV1` (pure, fixtures + oracle): the commands queued before one command that grow OTHER images (shards, `host`) still take their projection (less what they already grew) from the same host volume. `openBuildDiskQueueV1` returns it as `hostAheadBytes`, and `awaitDiskWatermarkV1` adds it to the host growth it waits for. Same-image rows stay with the image ledger.
- Not done: growth in the middle of a link/test run (impossible on macOS while attached, see above). The only mid-run remedy that exists stays the quiescent `recoverStorage` (leave, stretch, restore) of the lane, which applies where the caller can retry (native component pass); `repo cargo` itself has no retry, so a first run of an unseen key can still exceed its projection. Its row is raised when it outgrows the projection (existing watcher), so the next run is sized for it.

### Tests

`📍️placement/🧪️tests/🟦️.ts`: new fixture groups `projected` and `hostAhead` against code and the independent Python oracle; policy/schema validity includes `projection`. Suites passing: placement (all), lane image, `💽️disk`, `🧹️disk-watermark`, pool-claims; typecheck of the 9 touched files clean (`shard-typecheck-4.log`).

## Live verification status (2026-12-08)

- `repo capacity run --memory=4000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --no-run` was started (log `🗑️generated/shard-growth-live.log`) but stayed queued in the scheduler at position 2 for over 5 minutes. No build result yet.
- `repo capacity run --memory=3000 -- repo run os-hub:dev` (log `🗑️generated/shard-boundary-2.log`) was still in graph planning, with host capacity granting 0 MB for the slice. The boundary error has not appeared in it.
- Both runs are left running. Rerun or read the logs when the host has capacity.
