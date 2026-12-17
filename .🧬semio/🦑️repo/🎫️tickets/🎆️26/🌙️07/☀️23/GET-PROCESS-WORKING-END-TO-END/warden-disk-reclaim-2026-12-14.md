# Warden disk reclaim: lanes destroyed under a running build, futile image eviction (2026-12-14)

## Findings

1. Why `p5931d` was not protected. Every lane removal (`removeLaneV1`) only took the lane collection claim and checked the lane marker lease (`laneLiveV1`). That lease is "holder alive and (recent activity or an active descendant)": a launcher whose cargo is not its descendant (detached `repo cargo`, test runner) or a lane in `new`/waiting state pins nothing. The compiler-lock guard (`compilerActiveInLaneV1`) existed only in `collectIdleLanesV1`'s loop; the orphan reaper in the same function, the pool trim, the space eviction, the `plan.removeLanes` removal of `repo cache gc`, and the reset all skipped it. The whole-machine hard reclaim (`repo cache gc --reclaim=N`, no `--area`) reached them.
2. Host accounting. The hard level named no area, so `repo cache gc` collected every area, including the image-resident `unit-cache`/`cargo-store` (soft level and inode driver named them explicitly). `collectRustImageV1` also let the host need drive removal of lanes living in the shared image, which frees no host byte (the image file keeps its blocks). Hence "futile, freed 0 B" 150 times and the destroyed lane.
3. Idle-image host-block return already exists (`reclaimNativeImageV1`, `repo cache gc --idle`, the warden `compact` scope, oversize retirement). The warden already prefers it when the host is below a mark and an image holds reclaimable blocks. It cannot help the 40 GiB `fixed.dmg`: macOS unmaps only containers up to 32 GiB and the journal refuses whole retirement ("Oversize image rust kept (journal)"). Those blocks only return when the rust image is recreated under 32 GiB (or sharded), which deletes persistent state and is left to the operator.

## Fixes

- `🧵️lane/🛡️busy`: `laneHeldByBuildV1` (compiler lock below the lane, working directory or open file of a live process; `/proc` on Linux, one `lsof` listing on macOS, fail closed) is asked by `claimLaneCollectionV1`, the one choke point of all lane removals.
- `repo cache gc --host` (ledger `cacheHostAreaIdsV1`: controls and trees only). The warden's hard level, the soft level (`source-snapshots` only) and the inode driver no longer name any image-resident area.
- `collectIdleLanesV1`/`collectRustImageV1`: the host need counts only lanes that live in an image of their own; `evictIdleLanesForSpaceV1` skips lanes of the shared image when it relies on image retirement.

## Tests (language-agnostic JSON fixtures)

- `🧪️tests/🏠️host-areas/🔣️.json` (+ the authored warden corpus now carries `--host`, checked by the Python oracle).
- `🧵️lane/🛡️busy/🧪️tests/🔣️.json`.
- `🧹️gc/🧪️tests/🧵️host-relief/🔣️.json` rows for shared-image and mixed lanes.
- Unrelated failures seen in the neighbouring suites: stale imports (`reclaimUnitStorageV1`, `queuedWorkspaceKeysV1`, `assertCargoGcRemovalV1`, `laneLearnedBytesV1`, `laneAsidePathV1`), a supersession claim test and a host-free-space dependent measure test.

## Open

- Every `repo cache gc` run (also the new `--host` one) still ends with exit 1 after the collection: the post-collection check reports `cargo/home/.semio-ready` missing in the rust image and `repo tools setup all` does not restore it ("still incomplete after the repair"). The warden therefore logs `failed` even when nothing is wrong with the reclaim. Not caused by this change; it needs its own ticket.
- The 40 GiB `fixed.dmg` keeps its host blocks until it is recreated under 32 GiB or sharded; no safe online option exists on macOS (UNMAP stops at 32 GiB containers).
