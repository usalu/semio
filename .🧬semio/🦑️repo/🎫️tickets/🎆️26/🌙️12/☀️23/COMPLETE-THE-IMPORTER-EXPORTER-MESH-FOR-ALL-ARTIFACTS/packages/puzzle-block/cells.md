# puzzle-block: cells

State 2026-12-23 23:00: **every target cell is written; no cell has been compiled or tested.** `mesh-matrix.py` reports all six artifacts complete, which means declared and mounted only. No cell is done in the brief's sense yet.

Per-cell evidence (proving test and oracle): [puzzle2d.md](puzzle2d.md), [puzzle3d5d.md](puzzle3d5d.md), [block.md](block.md). Where they say that meshes are not registered or that large downloads carry no notice, this file is newer.

| artifact | import | export | n/a |
|---|---|---|---|
| puzzle 2d | json, txt, svg, dxf, dwg, pdf | json, txt, svg, dxf, dwg, pdf, png | png import: not a target |
| puzzle 3d, 5d | json, txt, zip, gltf/glb (one new part) | json, txt, zip, gltf/glb, obj, stl, ply, png | |
| block 2d | json, txt, zip, svg, dxf, dwg, pdf | json, txt, zip, svg, dxf, dwg, pdf, png | png import: not a target |
| block 3d, 5d | json, txt, zip, gltf/glb (one new representation) | json, txt, zip, gltf/glb, obj, stl, ply, png | |

## Verification

| step | state |
|---|---|
| lock refresh, puzzle and block workspaces | requested, not in place |
| lock refresh, hub | in place at 22:23; the block composition changed afterwards, requested again |
| `-p semio-s-plugin-puzzle-assembly` (local) | **failed before compiling**: not enough free memory on this machine (run `20261223T204035967Z-94441-9of7iq`); use `fleet-when-fresh.sh` |
| every other check and test | not run |

Order after the refresh (one submission per workspace): puzzle (assembly), puzzle 3d, puzzle 5d, puzzle 2d, block, hub.

## Decisions

- One assembly crate, `🧩️puzzle/🔨️modules/🧩️assembly`, writes all mesh files; block reaches it through `🧱️block/🔨️modules/🔀️exchange`.
- glTF keeps one named node per piece and is Y-up; OBJ is Y-up; STL, PLY and PNG stay Z-up.
- A piece without a resolvable mesh is written as a unit box and reported as a loss.
- Both hub compositions (`🌎️hub/🧩️compositions/🧩️puzzle`, `🧱️block`) register `mesh_asset_declarations()`, so catalog meshes reach the guest.
- Large downloads carry the loss notice (`ArtifactDownloadOutput::with_notices`, new framework API, not compiled yet).
- The crate `semio-s-artifact-puzzle-2d-pdf-export` is removed; the puzzle composition declares `semio_s_artifact_puzzle_2d::artifact`.

## Open

- 16 mesh urls in shipped puzzle examples exist in no mesh catalog (pre-existing data).
- Size limits: puzzle part import 256 KiB, block imports 4 MiB.
- No editor-level test for the puzzle 3d/5d format argument and `data:` URL import.
- `📋️build-owners.json` still names the removed pdf crate.
- Unmounted orphan `📥️import-snapshot-work` in puzzle 3d and 5d.

## Fleet attempts, 2026-12-24
Locks for puzzle and block (root, 2d, 3d, 5d) are refreshed; hub locks are not. No test or check of this package has compiled or run yet.
- `20261224T001646735Z-98976-8ie1r2`, `20261224T001721271Z-18928-eeglzv`: refused, no eligible worker (helper since fixed).
- `20261224T012923896Z-15603-j0mwo9`: g1-m20 busy ("no ready checkout candidate"), not retried by `fleet-turns.py`.
- `20261224T013817779Z-41638-f2ge2z`: upload failed, fleet content store full (HTTP 507). Reported to the coordinator.
- 2026-12-24 04:40: `20261224T023812586Z-77695-qktvbu` ran the board round-trip on g1-m15 and ended with status 1 without naming an error; the following `cargo check` of the 2d workspace found no free worker for 60 minutes. Resubmitted.
- PAUSED by the coordinator (weekly usage limit; shared stdio code is tested first). Open state: nothing in this package has compiled or passed. Next when resumed: `cargo check` of the puzzle 2d workspace (or the board round-trip test), then 3d, 5d, block, assembly, hub compositions (hub locks still unrefreshed).
