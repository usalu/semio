# Cargo Lane Reaping, Eviction Before Refusal and Workspace Cap (2026-12-08)

Follow-up of `📓️disk-pressure.md`. All paths are below
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## What was found

- Lane shards already exist. `u/l/<id>` is a root of the rust `imageShards` rule (`needBytes` 8 GiB, headroom 100 %, so 16 GiB images; `.cache/b/r/shards.jsonl` shows `p7da2a` with 17179869184 bytes and `df` shows it as its own 16 GiB volume). The 22.7 GB orphan `p73266` was never a shard: it was born inside the main image (no ports at birth, or a killed build before the shard existed). Item 4 therefore needs no new mechanism, only the reaping below so a lane that never got its shard or its `lane.json` is not kept forever.
- The `repo cargo` gate is native Rust (`🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`, `host_guard` and `collect`): it already ran a ladder (unit hashes, pool retire, budget) before refusing at the critical mark (8 GiB, `criticalHostFreeBytes` of the image relief protocol), but the lane stages only trimmed the pool to its count and byte bounds. They never removed lanes for the free space that the gate lacked.
- The collector `collectIdleLanesV1` was only called when a byte need existed, and it listed orphans like normal lanes; orphans without `lane.json` were removed only as ordinary idle lanes, never on their own.

## Changes

### Policy (schema first, both copies)
`pool.orphanGraceMilliseconds` = 900000 (15 min) and `pool.maximumLanesPerWorkspace` = 4 in
`⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json` and the native copy
`🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧬️schema/🔣️.json`; three bilingual messages `orphanLanesReaped`, `laneWorkspaceCapped`, `lanesEvictedForSpace` in both.

### TypeScript (`⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts`)
1. Orphan reaping: pure `planOrphanLanesV1` (no `lane.json`, no claim, no live marker, unused for the grace, oldest first); `orphanProbesV1`, `reapOrphanLanesV1` remove under the lane's own claim. Runs at the start of every acquisition round inside the catalog claim, before the pool is read and a lane is chosen, and in `repo cache gc`: `collectIdleLanesV1` (`🧹️gc/🧵️lanes/🟦️.ts`) reaps first (dry run reports them), and `collectRustImageV1` now always calls it, so orphans go even when no byte need exists (`needBytes` 0 removes only orphans).
   - Fix found on the way: `listLanesV1` wrote `lane.size` into orphans, which refreshed the directory stamp the age is read from, so an orphan would never age out. It now records sizes only for lanes with a record.
2. Eviction before refusal: pure `planSpaceEvictionV1` (never claimed, held or requested lanes; not retained first, then retained, each least recently used `usedMs` first) and `evictIdleLanesForSpaceV1` (one lane at a time under its claim, retires the shard image, re-measures the host after each, stops at the gate). `acquirePooledLaneV1` calls it when the host is below `criticalHostFreeBytes`. The refusal stays the caller's, after the gate is still not met.
3. Cap: pure `planWorkspaceCapV1`; `trimPoolV1` applies it after the normal trim (`PoolTrimContextV1.workspaceCap`, default `pool.maximumLanesPerWorkspace`). Claimed, held, retained, product, recent-flavour and requested lanes are never victims but count, so a busy workspace may stay above the cap.
4. Shards: already in place (see above). Recommended follow-up, not done: a lane born without a shard while rule `enabled` is true should refuse the birth instead of falling back to the home image (see `admitNewLaneV1`/`ensureLaneImageV1`), and `repo cache status` should warn for any image above 32 GiB (the macOS unmap limit); the 96 GiB rust image and 36 GiB dependencies image are the pending recreations.

### Rust mirror (native `repo cargo`)
`🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`: `plan_orphan_lanes`, `plan_workspace_cap`, `plan_space_eviction` (pure twins), `reap_orphan_lanes`, `enforce_workspace_cap`, `evict_idle_for_space`; reaping runs in `acquire_pooled_lane` before `read_pool`, the cap after the lane is chosen. Hooks (`🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`): `shed_lanes` in the `idle-lanes` ladder stage, `evict_idle_for_space` as the last step of the `budget` stage (stops as soon as free space reaches the gate). No new ladder stage ids, so the unit-hashes schema is unchanged.

## Tests
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧟️lane-reaping/` (`🔣️.json` corpus, `🐍️.py` independent oracle, `🟦️.ts`): corpus parity with the oracle, orphan reaping on real temp dirs (recorded, young, live and idempotent), the collector in dry run and real, the workspace cap with explicit and declared values, eviction oldest first with a live lane kept, an unreachable gate.
- Rust: `the_reaping_laws_equal_the_typescript_vectors`, `an_orphaned_lane_is_reaped_...`, `a_short_host_evicts_...` in `🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs`, same corpus. NOT compiled or run (no cargo compile allowed in this task): run `repo cargo test -p semio-framework-repo-cargo-lanes` before relying on it.
- Bun: new file 8 pass; `🧵️lane` and `🧹️gc` suites: 317 pass, remaining failures are outside this change (`canonical-shared-compiler-destination-required` in retention workers, a missing `assertCargoGcRemovalV1` export in `🧹️gc/📏️tree`, product namespace collision text, supersession and provenance equality). Worker files are scripts and report "unhandled error" when passed to `bun test`.

## Not done
- Nothing stops a running build before the host volume is full (a watchdog that cancels the compiler child below a hard floor); design: the existing `NativeImageHostCritical` guard polled by the session (every `watchSensesMilliseconds`) calling `evict_idle_for_space`, then terminating its own child with a typed refusal when still below the floor.
- No live lane was touched; `p7da2a` has `lane.json` and a live holder.
