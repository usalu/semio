# 🔺️ Workstream 6: quadratic triangles (Tri6) end to end (2026-12-13)

`mesh.order: quadratic` now reaches the solvers. The mesher's `MeshOutcome.quadratic` is consumed by the cold 2D engine path and by the mounted (stepwise, capacity-bounded) session.

## Engine (`✏️s/🔨️modules/🏗️fem/⚙️engine/📏️elements2d`)
- `Tri6Lst` already existed (3-point stiffness, 7-point mass). New folder `🔺️tri6-quadratic` adds, as inherent functions:
  - allocation-free cells for the mounted route: `stiffness_cell`, `mass_cell`, `geometric_cell`, `mounted_load_row`;
  - the `Element` mounted hooks on `Tri6Lst` (`mounted_node_id(_count)`, string close, `mounted_*_cell`);
  - consistent equivalent loads: `area_load` (uniform area traction), `edge_load` (linearly varying traction on edge 0/1/2, `TRI6_EDGES`), `point_load` (Newton inverse map, `natural_coordinates`).
- Integration: stiffness 3-point (exact for a straight-sided Tri6), mass and geometric stiffness 7-point (degree 5). The geometric stiffness was inexact before: the linear stress times two linear gradients is cubic, so the 3-point rule missed it. The cold `Tri6Lst::geometric_stiffness` now uses the 7-point rule too.
- `PlaneKind::coefficients(e, nu)` is the one constitutive source for plane stress and plane strain (`Tri3Cst` delegates to it).
- Assembly, modal, buckling and stress recovery needed no change: they were element-generic, and WS2 added Tri6 recovery (`recover_triangle_nodal_stress`, ZZ).

## Wiring
- 2D engine (`◻️2d/⚙️engine/◻️2d`): `MeshGeometry::of(outcome)` takes the quadratic mesh when present. `MeshedRegion` and `RegionMesh` carry `tris6` next to the corner triangles `tris` (`points` and `node_ids` then include the midside nodes, originals first). `build_nodes_and_elements` emits `Tri6Lst` with the usual ids `{region}_t{i}`. Area load and self weight on a quadratic region use the consistent vectors (corner 0, midside a third of the area).
- Viewers and exports keep the corner triangles (`tris`): a straight-sided Tri6 fills exactly its corner triangle, so contours, preview edges and the OBJ/STL export are unchanged.
- Mounted session (`✏️editor/🧵️session`): the mesh stage keeps `outcome.quadratic`; `MountedModelBuild.mesh6` drives a six-node commit (`pending_region_element_nodes` is `[_; 6]`, the close lane releases `mesh6`). The load build reads six positions and applies the area/gravity row to `Tri6Lst`; the buckling stage reads `geometric_cell`. `model_triangles()` yields the four sub-triangles `(n0,n01,n20) (n01,n1,n12) (n20,n12,n2) (n01,n12,n20)` so the live deformed shape follows the midside nodes.
- Budget: a quadratic mesh has about two nodes per triangle, so `quadratic_mesh_element_budget` clamps `mesh.maxElements` to two fifths of a triangle per free node slot (about 1 600 triangles at the 4 096 node slots). `mesh_element_budget` is unchanged for linear meshes.

## Tests
- `semio-s-fem-analyses`, module `accuracy_tests::quadratic_triangle` (8 tests, all pass). Oracle: `🧪️tests/🔺️quadratic-triangle/🐍️.py` (NumPy 2.5.4 and SciPy 1.18.1) writes `🧪️tests/🧫️fixtures/🔺️quadratic-triangle/🔣️.json`.
  - `tri6_element_matrices_and_loads_match_numpy`: stiffness, mass and geometric matrices (cold and mounted cells), area, edge and point loads of a plane-stress and a plane-strain skewed triangle, to 1e-10. The oracle inverts the monomial Vandermonde for the shape functions and integrates on a collapsed 6x6 Gauss rule.
  - rigid-mode, total mass and statically-equivalent-load identities; degenerate input is refused.
  - patch tests on a distorted 3x2 lattice: uniaxial stress exact for Tri3 and Tri6 in both formulations; pure bending (a quadratic displacement field, linearly varying edge traction) exact for Tri6 to 1e-9 and visibly not for Tri3.
  - cantilever, tip load `P = 1`, `L = 6`, `h = 1`, plane stress. Timoshenko tip deflection 8.827 (Euler-Bernoulli 8.640). Engine and NumPy agree to 1e-9.

    | free DOF | Tri6 tip | Tri6 error | CST tip | CST error |
    |---|---|---|---|---|
    | 72 | 8.673 | 1.7 % | 4.768 | 46 % |
    | 240 | 8.773 | 0.6 % | 6.771 | 23 % |

  - modal (3 lowest frequencies) and buckling factor against NumPy `eigh` and `eig` on the dense matrices (1e-6); Tri6 first bending frequency 0.1394 Hz against Euler-Bernoulli 0.1419 Hz (-1.7 %), and the clamped-free column factor 0.2054 against Euler 0.2056.
  - a Tri6 plate plus a `Bar2` strut in one model: equilibrium, residual, modal and buckling run.
- `semio-s-artifact-fem-2d-engine`, `fem2d_engine::component::tests::quadratic` (4 tests, all pass): every region element is a `Tri6Lst` and the preview carries midside nodes at the edge midpoints; the area and self-weight reactions equal `p·A` and `ρ·t·A·g` to 1e-9 on both the native and the frozen path; a document cantilever under an area load beats an equal-DOF linear mesh against Timoshenko (within 5 %); modal and buckling through the bridge.
- `semio-s-artifact-fem-2d-editor-session`, `mounted_quadratic_region_matches_the_cold_solve_through_the_whole_pipeline`: the real mounted pipeline (six-node model build, assembly through the allocation-free cells, consistent area load, PCG) on a meshed quadratic slab reproduces the cold direct solve of `fem2d_solve_all` to 1e-6 of the largest displacement. It found and fixed an eager index in the six-node owner stage.

## Findings and limits
- A Tri6 next to a Tri3 across an edge is not conforming: the midside node hangs, its residual is unbalanced, and the patch test fails. Element order is therefore one document setting, and "mixed" models are quadratic regions with bars and beams (corner nodes) in one model, which is what the assembly supports and what the tests cover.
- Plane strain is still not selectable from the document: `build_nodes_and_elements` and the mounted build hard-code `PlaneKind::Stress` (`formulation` in `FemAnalysisSettings` is another workstream). The elements and their tests support both.
- The document has no edge or point-load kinds for continua. `Tri6Lst::edge_load` and `point_load` are the engine API for them and are tested at element and patch level; wiring them needs a schema addition.
- The deformed shape of the cold viewers still draws corner triangles; only the live mounted view uses the four sub-triangles.
- Mounted cell evaluation recomputes the Jacobian per cell (432 point setups per element). It is cheap next to the solve; a per-element cache would need a resumable owner in the element-build stage.

## Regression runs (all with `-j 4`, native)
- `semio-s-fem-analyses`: the 8 new tests pass; the rest of that crate was not re-run beyond WS2's 52.
- `semio-s-fem-elements2d` (mounted cells) 1/1, `semio-s-fem-static` 66/66.
- `semio-s-artifact-fem-2d-engine` 34/34 and `semio-s-artifact-fem-2d-editor-session` 43/43 (the 2D artifact is its own cargo workspace: run `cargo test -p ...` from `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d`).
