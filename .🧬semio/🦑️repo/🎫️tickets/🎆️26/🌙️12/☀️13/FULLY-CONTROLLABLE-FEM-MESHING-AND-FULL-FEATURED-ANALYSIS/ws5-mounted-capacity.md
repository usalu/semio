# 📏 Workstream 5: mounted capacity sized from `mesh.maxElements`

The mounted FEM sessions retained 4096 nodes and 16384 elements (`MOUNTED_ANALYSIS_NODE_SLOTS`, `MOUNTED_ANALYSIS_ELEMENT_SLOTS`), so one document stopped near 6144 triangles and was marked `truncated`. The capacity is now derived from one budget, the schema default of `mesh.maxElements` (50 000).

## Single source of the capacity

`✏️s/🔨️modules/🏗️fem/⚙️engine/🔢️sparse/📄️checkpoint-pages/🦀️.rs` (the lowest crate that needs it; `semio-s-fem-analyses-model` re-exports it):

| Constant | Value | Meaning |
|---|---|---|
| `MOUNTED_MESH_ELEMENT_BUDGET` | 50 000 | `mesh.maxElements` default: 2D triangles, or 3D footprint triangles |
| `MOUNTED_SOLID_LAYER_ALLOWANCE` | 2 | layers through the thickness for which a full footprint is retained |
| `MOUNTED_DOCUMENT_HEADROOM` | 4 096 | slots for document-owned nodes and elements |
| `MOUNTED_PLANAR_NODE_SLOTS` / `_ELEMENT_SLOTS` | 37 430 / 54 096 | 2D: two thirds of the triangles (the margin `mesh_element_budget` assumes) plus headroom |
| `MOUNTED_ANALYSIS_NODE_SLOTS` | 104 098 | 3D: footprint nodes once per layer boundary |
| `MOUNTED_ANALYSIS_ELEMENT_SLOTS` | 304 096 | 3D: 3 tets per footprint triangle and layer |
| `MOUNTED_SCALAR_SLOTS` | 624 588 | solver vector length, 6 dofs times the 3D node slots (was a hidden 24 576 that capped PCG at 4096 nodes) |
| `MOUNTED_GUEST_MEMORY_BYTES` | 2 GiB | the wasm `--max-memory` |

A solid with more layers than the allowance keeps a proportionally smaller footprint through the existing fair-share clamp in the 3D staged step; its report says `truncated`. `mesh_element_budget(50_000, nodes, elements)` now returns 50 000 in 2D.

## Every place that encoded the capacity

- Engine model slots and the shared `MountedAnalysisModel`, `PagedList` const generics (above).
- `PcgVector`, `MountedScalarSlots` and the PCG construction and restore limits (`MOUNTED_SCALAR_SLOTS`). This was the hidden cap.
- 2D owner catalog `🧵️session/🪪️session-constants-and-owner-catalog`: `SESSION_MAXIMUM_NODES` / `_ELEMENTS` now the planar slots. The three string claims (`ModelStrings`, `AssemblyDofStrings`, `VisualStrings`) charged one 16 KiB page per generated id, which at 50 000 triangles is about 7.8 GB of process credit. They now pack ids by `SESSION_GENERATED_ID_BYTES` (32) through `string_roots`.
- 2D model-window visual job (`FEM2D_VISUAL_MAXIMUM_*`) uses the planar slots. `Fem2dFixedOrder<N>` held `[Option<usize>; N]` inline, which at the new sizes would be 1.5 MB in a lease; it is now a `Vec` bounded by `N` that grows with what is pushed.
- 3D visual-job contract: `MAXIMUM_FIELDS`, `MAXIMUM_ANALYSIS_ELEMENTS`, `FEM3D_SOLVER_PAGE_COUNT` (3253 pages, about 52 KB of page pointers per solver view), `FEM3D_PROCESS_BACKING_*` all derive from the slots without change.
- Wasm linear memory: `.cargo/config.toml` `[target.wasm32-wasip2]` `--max-memory` 512 MiB to 2 GiB (see memory).
- Fixtures by hand: `🧮️analyses/🧪️tests/🧫️fixtures/📦️physical-owners` (`logicalLimits`), `🔢️sparse/🧪️tests/🧫️fixtures/⛽️publication-grant` (`maximumOrder` 624 588 and the rejected case 624 589), 2D session fixture `shellCredit` (now only `slots`; bytes derive from `SESSION_MAXIMUM_BYTES`).
- Turn budgets in tests: PCG construction close loop and the 2D mesh-drive close loop now scale with the order and `SESSION_MAXIMUM_ELEMENTS`.
- Unchanged on purpose: per-turn grants (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`, 16 MiB capacity per turn), `SESSION_UNITS_PER_STEP`, `SESSION_MESH_OPERATIONS_PER_STEP` (256) and the 8 ms step ceiling. They are per step, not totals, so large meshes stay stepwise. The 128-point domain slots and 64-point boundary limits bound the region outline, not the mesh.

## Memory

Measured sizes: `Node` 48 B, `Elements` 256 B, `SparseTriplet` 24 B. A tetrahedron costs about 3.9 KB in total (element, five id strings, 144 stiffness triplets); a triangle about 1.2 KB.

- 2D, 50 000 triangles: about 100 MB. Fits the old 512 MiB.
- 3D, 50 000 footprint triangles on 1 layer (150 000 tets): about 0.6 GB; on 2 layers (300 000 tets): about 1.2 GB. Neither fits 512 MiB, hence 2 GiB (below the wasm32 4 GiB limit).
- Test `a_full_default_mesh_fits_the_guest_linear_memory` reads `.cargo/config.toml`, checks the flag equals `MOUNTED_GUEST_MEMORY_BYTES`, and asserts the full extrusion stays under three quarters and the planar mesh under an eighth of it.
- The change to `.cargo/config.toml` is fleet-wide (uniform flag by design, all plugin fingerprints change). It was 512 MiB for the idle-footprint ticket; revert only together with lowering `MOUNTED_SOLID_LAYER_ALLOWANCE`.

## Interactivity

- The mesh stage is the stepwise `MeshBuild` (256 operations per step, one fuel per step, progress frame carries elements against the budget, drop cancels).
- New 2D test `the_mounted_session_reaches_the_full_default_element_budget` meshes a unit square with size 0.004 and budget 50 000: 50 000 to 51 000 triangles, `truncated`, progress total 50 000, over 100 steps, every owner retires.
- Existing `cancelling_mid_mesh_retires_the_build_cleanly` still passes with a 50 000 budget.

## Tests (native, `-j 4`)

- `semio-s-fem-analyses-model`: 10 pass, including `the_mounted_slots_hold_a_full_default_mesh_budget` and the memory law.
- `semio-s-fem-sparse` 16, `semio-s-fem-analyses-assembly` 12 and `semio-s-fem-sparse-pcg` 30 pass.
- `semio-s-artifact-fem-2d-editor-model-window` passes.
- `semio-s-artifact-fem-2d-editor-session` (run from the `◻️2d` workspace): all pass except `mounted_quadratic_region_matches_the_cold_solve_through_the_whole_pipeline`, an index panic at `model-build-job` 364 for Tri6 (`order: quadratic`; known open item, Tri6 is not consumed by the assemblies, other worker).
- 3D (`🧊️3d` workspace): new `the_mounted_slots_reach_the_default_mesh_budget_through_the_layer_allowance`; the demo numerical-child test and the rest of the session lib pass; `fem3d_production_numerical_child_solves_house` ran for over 30 minutes without finishing and was abandoned. It is the house turn-budget and SciPy test that ws3b lists as awaiting the fixture regeneration of another worker, and it was not touched.
- Not run: wasm `cargo check` of `semio-hub-fem-component` (it needs the hub build, 35 to 120 minutes).

## Open

- A real 50 000 triangle 3D solve was not exercised natively (debug build); only the capacity arithmetic is tested.
- Modal and buckling admission (`MountedEigen::admits`) still bounds the dense subspace at about 950 dofs; that is the eigen owner budget (`SESSION_EIGEN_OWNER_BYTES` 256 MiB), not the mesh capacity.
