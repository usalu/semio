# Compiler Image Storage Shortfall in boot-components

## Symptom
`playground:stage:boot-components` refuses with `Native build storage refused: prototype-00-lean needs 5183 MiB ... 4163 MiB remain`, after `lane collection removed 0 lane(s) ... of 3 lane(s)`. The image `~/.l/3f08/x/p-16c1dec9` is 12.35 GB (workspace 4 GiB + lane birth floor 4 GiB + container overhead, the quote of `darwinCompilerLaneGeometryV1`).

## Root cause
The gate (`admitPassStorageV1`) reclaims through `reclaimUnitStorageNativeV1`, which only runs the native single-flight collector. Its lane stage (`reclaim_idle_lanes`, `plan_idle_lanes` in `unit-hashes/🦀️.rs`) removes a lane only when it is unclaimed, not restart-held and idle for `idleLaneMilliseconds` (30 min). Every lane of a boot, and of the boot before it, was used minutes earlier, so the collector reports 0 lanes and the gate refuses.

The three lanes at the failure (read-only probe `lane-pool-probe.ts`): `p63a17e` 6.97 GB logical (3.6 GB on disk, last boot's pass lane, 36 min idle at probe time), `q001cc9` product lane 3.4 GB (1.8 GB on disk, retained 24 h, evicted last), `p3283ba` 12 MB (restart-held for 30 min after the failure). None was claimed; all but the 12 MB lane were evictable. `planSpaceEvictionV1` lists `p63a17e, q001cc9`; the idle window was the only thing keeping them.

The pressure shedding that ignores the idle window (`shedIdleLanesForHeadroomV1`, wrapped by `relieveUnitCacheRootV1`) existed but ran only at the compiler workspace admission, never at the component storage gate. The lane device equals the image device, so `laneShortfall` is undefined and no lane-level recovery applies either.

## Fix
- `driver-stages/🟦️.ts`: `reclaimStorage` now calls `relieveUnitCacheHeadroomV1(store.storage, needBytes, ...)`: the native collector first, then idle lanes shed oldest first (unretained before retained), never a claimed or restart-held lane, each under its own claim after its provenance is published.
- `capacity/♻️recovery/🟦️.ts`: `relieveUnitCacheRootV1` forwards the collector's report lines (`write`), so the refused-gate log still shows the lane collection line.
- `packages/typescript/💾️storage/🟦️.ts`: re-exports `relieveUnitCacheHeadroomV1`.
- Tests in `capacity/🧪️tests/⏳️declared-wait/🟦️.ts`: report forwarding, and the gate wiring (no native-only reclaim).

## Image sizing
Not changed. After the shed the pass needs about 5.2 GiB against 4.1 GiB free plus 5.4 GiB reclaimable on disk; one boot's peak (largest lane 3.6 GB on disk, cargo 1.6 GB, components 0.25 GB) fits the 11.5 GiB image. A mounted APFS image cannot be resized, the quote is `growth: "not-guaranteed"`, and the parent child limit is the 16 GiB parent. A larger quote would need a re-birth and a larger parent; only worth it if a boot's real peak keeps growing.

## Existing image
No re-birth and no deletion needed; the fix is pure code. The stale lanes `p63a17e` and `q001cc9` are shed automatically by the next gate refusal-path reclaim.
