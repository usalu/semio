# Convergence Report: Process and Plugins Scope

Review bundles live in `~/semio-offline-backup/review/NNNN/`. Nothing here has been compiled or tested yet; see the check log in `🗑️generated/converge-check.log`.

## Plugins (process3d, cad, norm, stdio)

- 0017-0020, 0029 `Cargo.lock` (procedural bridge, generation3d, gis bridge, gisterrain, gltf): fleet version taken. The local change only recorded the local crate splits, and cargo regenerates the rest.
- 0021 process3d `mesh-import` test: merged with the fleet. The newly added fleet test is kept in its local form, with the tree-model `input` field on every `ProcessStep`.
- 0022 process3d `editor` `🦀️.rs`: merged with the fleet. The tree-model piece actions, the `declare_piece_actions!` call and the removeStep wording are kept. The context menu now lives in `panels/artifact`, where `.action("undo")` and `.action("redo")` became `.command(...)` to follow the fleet rename.
- 0023 process3d `interaction-behavior` test: token merge of local and fleet; verified identical to the bundle merge.
- 0024 process3d viewer integration test: fleet version plus `input` on the `ProcessStep` constructions. The fleet carries the same large-timeline refusal change as local.
- 0025 process3d host `retained-laws` test: merged. The new fleet test uses `process3d_append_input` (local form).
- 0026 cad `linked-edit`: fleet version taken. The code is identical to local; only a docstring differs.
- 0027 norm `browser-routes` test: fleet version taken. Local differed only in a `requireTestPythonV1` import from the process tree, which is now owned by the other agent.
- 0028 stdio step `geometry` unit test: fleet version taken. Local only added a debug `SEMIO_STEP_EXPORT_DIR` dump.

## Obsolete local work

- Local Cargo.lock crate splits (superseded by the fleet's crates).
- The `SEMIO_STEP_EXPORT_DIR` debug dump in the step test.

## Left to others

- The files under `🧰️framework/🔨️modules/🏃️process/` and the repo tool were reset to the fleet version; the other agent owns re-applying local work there.
- Earlier merges of those files are saved in `~/semio-offline-backup/live-before-fleet-first*.tar`.
