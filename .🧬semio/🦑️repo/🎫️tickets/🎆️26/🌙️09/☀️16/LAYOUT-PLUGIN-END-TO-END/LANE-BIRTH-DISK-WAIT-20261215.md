# Dev server waits forever for the image of a new lane (host-free)

## Symptom
`[repo cargo] no room for the image of the new lane <id> yet (host-free); waiting N s` with a new lane id every minute, for more than 50 minutes, in `playground:stage:boot-components`.

## Findings
1. Why a new lane. There is no lane to reuse. `.cache/b/r/m/u/l` is empty and `shards.jsonl` shows all four lane images (7 and 8 GiB) as `retired` (last at 19:40). No lane record, no claim file and no live compiler exist, so nothing is held by a dead pid and nothing is left to evict; "idle lanes are evicted only if unclaimed" is not the limit. The lane of the Layout check was retired earlier (idle lane retirement and the 4 GB `cache gc --reclaim`). Lane identity is `workspace key / crate-set key` (`lane.peaks` holds 12 such keys, peaks up to 14.6 GB), so the describe stage (snapshot root `b131442c3fc9`) would not have shared a lane with the workspace check even if one had survived. The lane id changes per attempt because every refused birth removes its empty lane directory and the pool picks a new random id (`p<hex>`).
2. The real limit is not the 24 GiB rust `needBytes`. `ensureNativeImageShardV1` (`nativeImageShardCapacityV1`) refuses `host-free` when `hostFree - hostFloor(volume) < want`. The volume-scaled host floor is 10 % of 228 GB = 22.8 GiB (`hostFloor` in the shard schema), host free is 20 to 22 GiB, so no image of any size can be declared until about 31 GiB are free. Contradiction in the code: `cutBirth` in `ensureLaneImageCoreV1` cuts the capacity with the machine floor (13.5 GiB), reports a fit of 8 GiB, and the shard birth then refuses with the 22.8 GiB floor. The pool waits without bound (`laneBirthVerdictV1`: refused means wait), "never entering the home image".
3. Free space is not the problem inside the rust image: `.cache/b/r/m` has 21 GiB free of 27 GiB (the 29 GB `fixed.dmg` is sparse, 11 GB allocated on the host). That space is already declared and counted against the commitment budget, so a lane living there declares nothing new.
4. `repo cache gc --dry-run --reclaim=12GiB`: nothing more eligible (0 lanes, 0 incremental sessions, 767 unit hashes kept, 0 held). `~/.lv/o/3f08/c/860ae7e4ebc7` (2.2 GB) has no holder, `b131442c3fc9` is the dev server's source root and stays. The 19 GB under `3f08/s` is the checkout store (clone-shared, 3.8 GB per root as du counts it). Nothing was deleted by hand.

## Fix
- `unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts`: new pure `laneHomeFallbackV1`: when the birth is refused `host-free` and the mounted home image holds, inside itself, at least the larger of the lane's working set (required bytes, learned peak of its crate set) and the smallest birth (4 GiB), the lane lives in the home image. Other refusals (`commitment`, `budget`, `cap`) and a home image without that room still wait.
- `.../🧩️image/🟦️.ts`: new `laneHomeFreeBytesV1` (free bytes inside the home image, through the replaceable world).
- `.../🏊️pool/🟦️.ts` (`acquirePooledLaneV1`): a fresh lane takes that outcome instead of polling; the existing background relocation moves it into its own image once the host has room.
- Contract line of `🧪️tests/⏳️birth-wait` updated.

## Tests
- `📍️placement/🧪️tests/🟦️.ts`: new case for `laneHomeFallbackV1` (fits, below the smallest birth, below the working set, unmeasurable, other refusals). `repo test-file`: 13 pass.
- `🧪️tests/⏳️birth-wait/🟦️.ts`: new case, a fresh lane with a refused host and a roomy home image is acquired in the home image and says no `poolBirthWaiting`; with a 1 GiB home image it keeps waiting and is cancelled. 5 pass. Admission 13, pool-model 6, fit 2, pool-claims 16 pass.

## Not done / needs the user
- The running dev server (pid 33322) has the old code in memory and keeps polling; it must be restarted to pick the fix up (not done here).
- Risk accepted by the fallback: a lane written into the home image can push host free below the 22.8 GiB floor (the floor guards declarations, the compiler lane admission still guards writes). Alternative without the fallback: free about 10 GB more on the host (compact the idle rust image when no compiler runs, retire the unheld snapshot root `860ae7e4ebc7`).
- Free space now: 20 GiB on the Data volume (no space freed by this work).
