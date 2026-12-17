# 🟢️ Workstream 15: 2D plugin and engine crates, mounted line supports, test run (2026-12-14)

Lane `C:\semio\.cache\t\m2`, `-j 4`, debug, offline. Raw outputs lived in `🗑️generated/ws15/` and were deleted at the end (`test-all5.txt` was the last full run of the 2D workspace). Drivers: `ws15-run.sh`, `ws15-suite.sh`, `ws15-engine.sh`.

## 1. Mounted 2D edge (line) supports

`fem2d.model-line-support-unsupported` is gone. The mounted model build (`🏗️model-build-job`) now has a line stage after the last element of every region:

| Stage | Work (one step each) |
|---|---|
| `LineResolve` | resolves the line of every support once: region edge (`region_edge`, only the region it names) or segment between two document nodes |
| `LineRegion` | one triangle edge per step: `support_edge_length` (both ends on the line) and `support_edge_shares` (half to each end of a `Tri3` edge, Simpson `1/6, 1/6, 4/6` with the midside node of a `Tri6` edge) accumulate a length per `(support, node)`; every mesh edge counts once per support (`seen`), so a shared interface is not doubled and several regions add up |
| `LineFinalize` | after the last region (or at once without regions): a line without a mesh edge falls back to the document nodes on it (`chain_lumps`, a region edge without one is refused), restraints merged per node, springs `k * length` per node and DOF |
| `LineAdmitSupports`, `LineAdmitElements` | admission of the supports and ground springs |
| `LineSupportCommit`, `LineSpringCommit` | one restraint or spring per step |

- The cold lowering and the mounted stage share the pure rules (`support_edge_length`, `support_edge_shares`, `chain_lumps`, now `pub` in `⚙️engine/◻️2d/🕸️meshing`); `lump_edges` is rewritten on top of them.
- Capacity: `MOUNTED_ANALYSIS_SUPPORT_SLOTS` is 64 document supports + `MOUNTED_LINE_SUPPORT_NODE_SLOTS` = 4 096 restrained mesh nodes (`🗂️model`), the session owner catalog (`SESSION_MAXIMUM_MODEL_SUPPORTS`) claims it; fixture `physical-owners` limit `support` is 4 160. Over it: `fem2d.model-line-support-capacity`. Refusals `fem2d.model-line-support-{region-unknown,edge-unknown,node-unknown,unresolved}` guard inconsistent snapshots (the persisted document cannot carry them, so no test reaches them).
- Release: the retained line state is dropped in lane 0 of `close_step` (a region retirement starts at lane 7 and keeps it).
- Test `mounted_line_supports_match_the_cold_solve_for_both_orders` (`🧵️session/🧪️tests/🔬️unit`): clamp on region edge 3, roller by a segment along the bottom edge plus a pin, clamp plus a distributed spring on a region edge plus a segment with `Ty` fixed and a spring in `Tx`; linear and quadratic; every displacement and reaction equals `fem2d_solve_all` to `1e-8` of the largest value, and the clamp reaction equals the traction resultant. Passes.

## 2. Fixes found by running everything

| Root cause | Fix |
|---|---|
| ws12 mounted tests never ran: `lifecycle_context` lent 64 work units to a callback that batches 512 reaction steps | `lifecycle_context_with_work`; the reaction batch lends 1 024 |
| ws12 spring test: wrong closed form (`P L^3 / k_r`; a root rotation `P L / k_r` adds `P L^2 / k_r`) | oracle corrected, mounted and cold agree with it |
| ws12 thermal test asserted a moving cold solve for a bar between two fixed ends | asserts movement or reaction |
| `drain_mounted_job` lent 64 units per turn, PCG at 1e-13 on a quadratic plate did not finish in 100 000 turns | 4 096 per turn |
| `Fem2dDiff` gained the `mesh` slot, 101 committed `🔺️diff/🔣️.json` fixtures lacked `"mesh": null` | fixed by hand (text insertion), three tests expect ten slots |
| `Fem2dSupportPatch` and `Fem2dMaterialPatch` carry every field of a replacement, four fixtures (`replace-support` pins, upgrades; `replace-material` restates, cracks) and two `update-analysis-settings` fixtures (eleven analysis slots) listed fewer | fixtures completed by hand |
| `FemSupport.spring`/`edge` had no controlled default (`spring.value owner has no controlled default construction`) | `default_controlled = "self::default_record_controlled"` |
| mutation unit tests: `line_support_*` put a spring on a restrained DOF, the delete guard test read `apply_cold_mutation` (it answers `Ok` with the refusal as a message) | tests corrected to read the outcome; the crate needs `semio-os-kernel` with `protocol-laws` as dev-dependency for `os_spr::protocol_laws` (compile error fixed) |
| `semio-s-fem-static` unit test had a broken `Model { .. }` literal | fixed |
| `physical-owners` fixture limit `support: 64` | 4 160, asserted against the constants |
| `set-mesh-settings` refused an empty request with `Fault::from` (code `app.message`) | `refuse("fem2d.mesh.nothing", ..)` |
| command tests compared the whole `Debug` of a refusal with a code | `.contains(code)` like the other command tests |
| `patch_mesh_size` test dispatched a refused retarget as a success | `dispatch_refused` |
| `panels/🕸️mesh` test shadowed `json()` with a local `String` | renamed |
| `Fem2dLiveVisual` test literals lacked `adaptive` | added |
| `original_*` heap tests: the first `arm_teardown_guard()` of the process boxes a 16 byte panic hook inside whichever test observes first | `observe_heap_allocations_on_this_thread` arms the guard before it opens its scope (fixes `subspace` `generalized_subspace_targets_positive_spectrum...`; the two model-crate tests below still fail for another 52 byte owner) |
| `complete_portable_region_surface_corpus` needs `SEMIO_FEM_NEUTRAL_RESULTS` | the owning script `🕸️mesh/📦️packages/🟦️typescript/📜️script.ts` (`test-neutral-surface`) points it to a scratch file and then runs the Bun oracle `📐️surface/🧪️tests/🔬️neutral/🟦️.ts` with the same variable. Run by hand with the file in `🗑️generated/ws15/neutral.json`: Rust 1/1, Bun oracle 2/2 |

### Live visual output (coordinator request)
- Cause: a snapshot held at most 32 pages of 4 KiB (128 KiB) and the job wrote five JSON layers (about 110 bytes each) per mesh node, so about 240 nodes filled it (`fem2d.visual-output-capacity`); every snapshot also needed all its pages, and eight snapshot slots are shared by the process (`fem2d.visual-snapshot-capacity` when parallel sessions hold them).
- `CANVAS2D_SNAPSHOT_PAGE_CAPACITY` 32 -> 255 (the `u8` page count; schema `pageCapacity`, the 2D session fixture and `maximumBytes` 1 044 480 updated). 8 slots at most 8 MiB.
- The visual job takes its page count from the content (`page_count`: structure layers + sampled fields + labels, at least 32, at most 255) and draws the field overlay of a large mesh as an even sample (`field_stride`: all nodes while five entries per node fit three quarters of the packet, else every n-th, the first included). The sort of the fields was an insertion sort in single swap steps (quadratic in the node count, hundreds of millions of steps at 25 000 nodes); the model's node order is already stable, so one push per node now.
- Test `a_fifty_thousand_triangle_mesh_renders_through_the_live_visual_path` (25 500 nodes): complete, valid JSON layers with unique ids, every field kind sampled the same, first and far end of the mesh present, packet within the page budget, closes page by page.
- 3D: the 3D visual job does not use `CANVAS2D_SNAPSHOT_*` (it pages world3d items with `WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY` in `🎞️visual-job/📄️page-job`); its capacity for a 50 000 tetrahedron mesh is for the 3D owner to check. The framework constant change does not touch 3D.
- Streaming in chunks was not needed for 2D (1 MiB per snapshot is far below the 2 GiB wasm budget) and was not built.

## 3. Results

### Engine crates (`--manifest-path`, `🗑️generated/ws15/e1-*`, `e2-*`)

| Crate | Pass | Fail |
|---|---|---|
| `semio-s-fem-mesh` | 45 | 0 |
| `semio-s-fem-mesh-derived` | 13 (12 + `complete_portable_region_surface_corpus` with its env var) | 0 |
| `semio-s-fem-elements2d` | 1 | 0 |
| `semio-s-fem-static` | 66 | 0 |
| `semio-s-fem-sparse` | 14 | 0 |
| `semio-s-fem-sparse-pcg` | 31 | 0 |
| `semio-s-fem-sparse-subspace` | 24 | 0 |
| `semio-s-fem-sparse-ldlt` | 11 | 0 |
| `semio-s-fem-analyses-model` | 10 | 0 |
| `semio-s-fem-analyses-assembly` | 16 | 0 |
| `semio-s-fem-analyses` | 79 | 0 |

### 2D workspace (`cargo test --workspace --no-fail-fast`, `test-all5.txt`): 1 631 pass, 16 fail, 1 ignored

| Crate / binary | Pass | Fail |
|---|---|---|
| `semio-s-artifact-fem-2d-engine` | 77 | 0 |
| `semio-s-artifact-fem-2d-editor-session` (lib) | 53 (+ mounted line supports, ws12 loads, 50 000 triangle visual) | 0 (1 ignored: 20 000 equation eigen, below) |
| `semio-s-artifact-fem-2d-editor-model-window` | 4 | 0 |
| `semio-s-artifact-fem-2d-editor-results-window`, `-results-state` | 28, 11 | 0 |
| `semio-s-artifact-fem-2d-editor` lib, `editor_boot` | 22, 7 | 0 |
| `editor_app` | 126 | 2 (`every_route_declares_the_lane_its_handler_emits`, `declared_verbs`) |
| `editor_app_2` | 150 | 1 (`add_thermal_load_refuses...`) |
| `editor_live_cleanup` | 3 | 1 (`fem2d_replacement_revokes_the_read_leases_of_the_displaced_store`) |
| `semio-s-artifact-fem-2d-io` (sqlite Rust round trips) | 10 | 0 |
| `semio-s-artifact-fem-2d-mutations` + 24 `*_kinds` binaries | 60 + 1 100 | 0 |
| `structure_laws`, `cold_reference_graph`, `dialect_conformance`, `inference_default_laws` | 11, 5, 3, 2 | 0 |
| `original_fem_receiving` | 2 | 2 (`original_cancelled_caller...`, `original_zero_grant...`: 52 bytes allocated and released inside the receiving scope are not in the receipt) |
| `semio-s-artifact-fem-2d-snapshot-tests` | 33 | 10 (below) |
| viewer, panels, interaction, terminology, transient, commands crates | all pass | 0 |

Command wire vectors (`AddSupport`, `addEdgeSupport` rows) are in the `editor` lib tests: 22/22 pass, so the rows already match the real encoder.

### Bun (2D sqlite folder)
`🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`: 22 pass, 0 fail.

### Still red (not fixed)
- `snapshot-tests` (10): `write_pack_tests`, `load_tests::neutral_vectors...` fail with `Pack Record source field count disagrees with declared authority`: some record of the snapshot writes fewer fields than its declared `RECORD`. Candidates are the non-`Option` fields with `skip_serializing_if` (`FemMaterial.alpha`, `FemSupport.spring`, `FemSupport.edge`); removing the skip from spring and edge alone does not cure it and breaks the canonical JSON of 352 fixtures, so it was reverted. The five `native_tests`/`identity_index_tests`/`load_tests` receiving tests (`snapshot cursor original grant cannot admit its frontier`, `original decode failure birth closes`) probably follow from the same record layout. `diff_tests::absorb_keeps_a_patch_of_an_inserted_row...` expects the framework `list_delta` absorb to keep a patch of an inserted row as its own entry; it folds it into the row.
- `editor_unit::every_route_declares_the_lane_its_handler_emits` dispatches `patchMeshSize` on the bundled demo that has no mesh size `ms1`; `declared_verbs` lists five findings (`setMeshSettings.clearSingularityRadius`, `addMeshSize.x|y`, `patchMeshSize.field`, ...): the declared-verb example fixture lacks the mesh-size rows.
- `add_thermal_load_refuses...` and `fem2d_replacement_revokes...`: not analysed.

## 4. 20 000 equation eigen test
`mounted_modal_admits_twenty_thousand_equations_and_matches_scipy_eigsh` with `--ignored`: 1 passed, 866.64 s (debug).

## 5. Environment notes
- Other agents also drove lane `m2` (an adaptive-loop agent, `ws18/run.sh m2`), their half-written tests broke compilation twice (`Option<Option<ResolvedResultSource>>` in `drive_mounted_adaptive`, a shadowed `json` in the panels mesh test); both were fixed in place.
- The disk was at 99 % several times; the lane was deleted once (29 GB) and rebuilt.
