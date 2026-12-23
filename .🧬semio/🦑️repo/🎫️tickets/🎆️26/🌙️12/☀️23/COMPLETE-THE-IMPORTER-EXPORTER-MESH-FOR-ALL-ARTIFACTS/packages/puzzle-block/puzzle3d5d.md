# puzzle 3d and 5d (agent claim name `puzzle-block`)

State 2026-12-23: **written, not compiled, not tested.** `mesh-matrix.py` reports 2d, 3d and 5d as `complete` (declared and mounted; that is not proof of working).

Paths are relative to `✏️s/🔌️plugins/🧩️puzzle`; `A` = `🗿️artifacts/<art>/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Cells

Editor = export format choice (`exportSnapshot` `format` argument) or file open and drop (`openImportSnapshot`, `importSnapshot`), with en/de labels.

| artifact | cell | state | proving test (not yet run) |
| --- | --- | --- | --- |
| 3d, 5d | export glb/gltf | written, editor, losses | `A/🚪️io/🧊️assembly/🧪️tests` `glb_holds_one_posed_node_*`, `concrete_forest_exports_*` (crate `gltf`) |
| 3d, 5d | export obj, stl, ply | written, editor, losses | `concrete_forest_exports_*` (`tobj`, `stl_io`, `ply-rs`) |
| 3d | export png | written, editor (assembly picture) | `concrete_forest_exports_*` (`png`) |
| 5d | export png | existing 2D board drawing leaf, now offered in the editor | existing `A/🚪️io/🧪️tests/🔬️unit` |
| 3d, 5d | import glb/gltf | written, editor: one new object / part (own mutation, undoable) | `a_gltf_file_becomes_one_*` |
| 3d, 5d | json, txt both ways | existing leaves, editor | existing tests |
| 3d | zip both ways | new leaves, editor | `the_zip_archive_round_trips_*` (`zip`) |
| 5d | zip both ways | existing leaves, now in editor | `a_zip_archive_of_the_forest_reads_back` |

Kinds: one constant pair per artifact (3d: `A/🧬️schema/🗿️artifact-identity`; 5d: `A/🧬️schema/📸️snapshot`); the three disagreeing 5d lists are gone; unused `kit_catalog_artifact_kind()` deleted in 3d. io-mesh fixture: only the 3d and 5d rows changed (`zip` added to 3d).
Routes (`A/🚪️io/📇️routes`): gltf, obj, stl, ply (3d also png, zip) added; assembly losses are warning diagnostics (English).

## Gaps
- No `PluginBuilder` composition root registers `delivery::mesh_asset_declarations()` (none found in the puzzle plugin). Until it is registered, catalog meshes are not delivered to the guest: they export as unit boxes with a reported loss. `data:` parts work.
- Large (segmented) downloads cannot carry a loss notice: `CompleteDownload` has no effects (framework).
- Part import is limited to `PUZZLE_IMPORT_TOTAL_BYTES` (262144 B). Mesh encoding runs in one step (no progress or cancel during it).
- 16 mesh urls in shipped examples exist in no mesh catalog (for example `/mesh/🧊️cylindric-🧊️capital.glb`): pre-existing data bug, reported as missing geometry.
- `🧵️retained/…/📥️import-snapshot-work` (3d and 5d) is an unmounted orphan that names missing symbols; left as is.
- Editor wiring (format argument, data URL import) has no dedicated editor-level test.

## Shared files touched
- `🔨️modules/🧩️assembly`: new `🗂️delivery/` (+ tests), `pub mod delivery` in `🦀️.rs`, `semio-framework` and dev-deps in its `Cargo.toml`.
- `Cargo.toml` (puzzle workspace): `semio-framework-hash`.
- 3d and 5d workspace `Cargo.toml`: `semio-s-plugin-puzzle-assembly` (3d also `stdio-zip`).
- Crate manifests with new deps: 3d io, 3d commands-document; 5d snapshot, 5d mutations tests, 5d command-mounts.
- Two 3d editor tests and one 5d editor test adapted (`read_as` is now `dataUrl`; publication signature).

## Next
1. Wait for the coordinator's lock refresh (requested: "manifests ready").
2. Check or test: `bash <ticket>/fleet-when-fresh.sh --on any --seconds=900 --language=en cargo check <3d or 5d workspace>`, then `test -p semio-s-artifact-puzzle-3d-io`, `-p semio-s-artifact-puzzle-5d-snapshot`, `-p semio-s-plugin-puzzle-assembly`, and the 3d/5d editor crates.

## Not run
No build or test of any crate. My one queued 3d io test build was stopped before it started (stale lock). `🔀️io-mesh/🟦️.ts` not run (the coordinator runs it).
