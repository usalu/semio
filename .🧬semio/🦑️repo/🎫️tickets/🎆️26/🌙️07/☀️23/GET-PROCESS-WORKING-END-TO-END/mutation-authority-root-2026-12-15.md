# Mutation Authority Root Failure (2026-12-15)

## Finding
`mutation_authority_workspace_root` is correct: the source is normalized lexically first (`./..` is not an issue), and `SEMIO_OFFLOAD_INPUT_ROOT` is only set by the offload worker. The offload planner also ships both root markers for this crate (checked with `reachedFilesV1` / `workspaceDeriveFilesV1` / `deriveMarkersV1`). A freshly captured copy `~/.l/3f08/c/<id>` holds both `📋️build-owners.json` and `📋️project.json` and is held by the dev pid (`.holders/<id>/<pid>`).

## Root cause
The whole short-base folder `~/.l/3f08` was deleted while the dev build was running (`~/.l` mtime 06:23, `3f08` absent afterwards; the dev log shows ENOENT on rustc-wrapper and "input vanished"). The deleter is `snapshotPruneOrphansV1` (also `snapshotRetireBaseV1`) in `📸️snapshot/🪨️lane-store/🟦️.ts`. It runs after every `repo cargo`/`test-file` of any agent and removed the folder with `rmSync(folder, recursive)` when the legacy lane base `3f08/s` was empty or absent, ignoring the checkout generations in `3f08/c`, which the other snapshot module holds by pid. `rm -r` removes root files first, so the derive saw no markers: a collateral error, not a derive defect.

## Fix
`snapshotRemoveOrphanFolderV1`: remove only the lane base `s`, then `rmdir` the folder, which fails (kept) when anything else such as `c/` lives there. Applied to both the orphan pruner and `snapshotRetireBaseV1`.

## Test
`📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts`: new case, a folder holding `c/<id>` with both markers keeps them and loses only `s`. `repo test-file`: 2 pass, 0 fail.
