# Spotlight exclusion of machine-local roots (2026-12-04)

## Problem
`mds` (2 GiB) and `fseventsd` (3.8 GiB) pushed the 16 GB host into swap. Snapshot lanes (`~/.l/<id>/s/repo-N`, ~182k files per lane) and `.cache` had no `.metadata_never_index`.

## Change
- `machine-state/🟦️.ts`: new `machineStateUnindexedV1(directory, platform)`. On darwin it creates the directory and an empty `.metadata_never_index` (`wx`, idempotent, never throws); no-op elsewhere. Marker name and platforms live in the protocol schema (`spotlightMarker`, `spotlightPlatforms`).
- `snapshotBaseV1` marks the overlay base `~/.l/<id>` (covers lanes `s`, stage overlays `sn`, `sp`, `sr`); new `snapshotMachineStateUnindexedV1(root)` marks the machine-state root (`.cache` or the declared `SEMIO_MACHINE_STATE_DIRECTORY`) per `snapshotRunV1`.
- `withStageOverlayV1` (land stage overlays) marks the overlay base when it is not injected.
- Tests: `machine-state/🧪️tests` (fixture `spotlight.json` plus Python oracle) and a snapshot test.

## fseventsd and image volumes (follow-up, not implemented)
Lanes are APFS clones of the checkout (`landSameDeviceParentV1`): a clone cannot cross devices, so moving lanes to a repository-managed sparse image (`.cache/b/*/m`, which already carry `.fseventsd/no_log`) would turn every file into a full copy and change the lane lifecycle (lease, journal, prune). Not a contained change. Follow-up: dedicated clone-capable APFS image volume for lanes, then reuse the silence policy of `native-build/storage/image/silence`. Until then marker files stop Spotlight; fseventsd journaling of `~/.l` remains (pruning idle lanes bounds it).

## Existing roots
Markers present at `~/.l/3f08` and `.cache` (created 13:40; code path creates them on the next `repo` command).

## Verification status
`repo test-file` (machine-state and snapshot tests) and `repo typecheck` were queued behind host capacity (swap crowded, memory pressure critical); the first test-file run was NOT RUN after 900 s, the reruns were still waiting when this was written. No result yet: rerun `repo test-file -- <machine-state tests> <snapshot tests>` and `repo typecheck -- <changed files>` when the host has capacity. Outputs go to the `🗑️generated-spotlight-*.txt` files here; delete them afterwards.
