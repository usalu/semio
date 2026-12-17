# 🔟️ ws21: Tet10 quadratic tetrahedra in the FEM engine (2026-12-14)

Part A of `ws20-tet10-and-mounted-adaptive-plan.md`, mirroring `ws6-quadratic-t6.md`. Engine only; no plugin workspace was touched.

## What
`Tet10` (10 nodes, VTK order `[n0 n1 n2 n3 n01 n12 n20 n03 n13 n23]`, 3 DOF per node) exists end to end in the engine: element, quadrature, mesh promotion, stress recovery, ZZ error, adaptive size exponent, assembly, static, modal and buckling (all element-generic, so no change there).

- Integration. Stiffness and thermal loads: 4-point degree-2 rule (exact for a straight-sided element, B is linear). Mass (degree 4) and geometric stiffness (cubic): positive 14-point degree-5 rule. Correction to the plan: 5 points are degree 3, the 4-point rule is NOT exact for the mass (the oracle reports a degree-3 residual of 3.6e-4), the 14-point constants were refined to machine precision on the moment equations by the oracle (residual 3.5e-17, no negative weight, weights sum to 1/6). Curved midside nodes are not supported by the 4-point stiffness; `to_tet10` always makes straight-sided elements.
- Consistent loads: body/self-weight comes from `mass()·g` as for Tet4 (rows: corner `-V/20`, midside `V/5` of `ρ·g·V`, `mounted_load_row`), thermal `thermal_nodal_loads`/`mounted_thermal_load_row`, `face_load` (uniform traction on a six-node face of the element: corners 0, midsides a third of `|A|·t`), `point_load` (Newton inverse map).
- Stress recovery: `recover` reports the stress at the four rule points (`ElementResult::Solid` with 4 entries; Tet4 reports 1). Corner stresses are the exact extrapolation `σᵢ = (Gᵢ − a·ΣG)/(b − a)` (`a = (5−√5)/20`).
- ZZ: nodal recovery at the 4 corner nodes (volume-weighted, linear over each element). Justification: the Tet10 stress is itself linear, so a corner-recovered P1 field has the order of the field it estimates, a midside recovery would add nothing and doubles the patch bookkeeping. The energy `∫σ:C⁻¹:σ` and the error are quadratic, so the 4-point rule is exact. Test: ZZ energy equals the external work `f·u` to 1e-9.
- Adaptive: size exponent `r = p + 3/2` for tets (2.5 Tet4, 3.5 Tet10).
- Engine settings: the engine has no 3D settings type (the 2D `MeshControls.order` is 2D only). The 3D order lives in the plugin schema `FemMeshSettings` (see "What the 3D plugin needs"). The engine entry point for the mesh is `to_tet10`.

## Files (all under `✏️s/🔨️modules/🏗️fem/⚙️engine`)
- `➗️formulation/🦀️.rs`: `gauss_tet(1|4|14)`, `shape_tet10`. Tests in `➗️formulation/🧪️tests/🔬️unit/🦀️.rs` (3 new).
- `🧱️elements3d/🔟️tet10-quadratic/🦀️.rs` (new): `Tet10`, `TET10_NODES`, `TET10_EDGES`, cells for the mounted route (`stiffness_cell`, `mass_cell`, `geometric_cell`, `mounted_thermal_load_row`, `mounted_load_row`, `mounted_recover_stress`), `face_load`, `point_load`, `natural_coordinates`, `volume`. `🧱️elements3d/🦀️.rs` registers it; `🧱️solids/🦀️.rs` made three helpers `pub(super)`.
- `⚖️static/🦀️.rs`: `Elements::Tet10`.
- `🕸️mesh/🧬️derived/🦀️.rs`: `Cell::Tet10`, `to_tet10` (edge map keyed by the sorted corner pair, midside points appended in first-use order; accepts wedge/hex through `split_to_tets`), `boundary_faces6`, `TET10_EDGE_CORNERS`. Tests (3 new) in `🧪️tests/🔬️unit/🦀️.rs`.
- `🧮️analyses/🪞️stress-recovery/🦀️.rs`: Tet10 measure, `TetrahedronView.order`, `tetrahedron_corner_stress`, nodal recovery over corners, `rebuilt_tetrahedron` (for the mounted estimate). `🧮️analyses/🎯️zz-error/🦀️.rs`: per-point computed stress for Tet10. `🧮️analyses/🪜️adaptive/🦀️.rs`: exponent. `🧮️analyses/📦️packages/🦀️rust/Cargo.toml`: `semio-s-fem-elements3d` moved from dev-dependency to dependency (needed by `rebuilt_tetrahedron`).
- Oracle and fixture: `🧮️analyses/🧪️tests/🔟️tet10/🐍️.py` (NumPy 2.5 + SciPy 1.18: monomial-inverted shapes, collapsed 6x6x6 Gauss-Legendre, sparse solve, shift-invert `eigsh`), `🧪️tests/🧫️fixtures/🔟️tet10/🔣️.json`, Rust tests `🧪️tests/🔟️tet10/🦀️.rs` (module `accuracy_tests::tet10`). Ticket: `ws21-tet10-oracle.py` (runner), `ws21-cargo.sh`.

## Tests (all native, `-j 4`, lane `m4`)
- `semio-s-fem-analyses`: 91/91 (79 earlier plus 12 new in `accuracy_tests::tet10`):
  - rules exact and positive in the oracle; element K, M, Kg (cold and mounted cells), thermal load, face loads of four faces, point load, 4 gauss stresses, volume against NumPy to 1e-10 (two skewed elements: steel and a soft sliver);
  - 6 rigid modes carry no force, total mass `ρV`, mass row sums `-V/20` / `V/5`, body load rows, face load equivalence, degenerate input refused;
  - patch tests on a distorted 2x2x2 block (one interior vertex moved, boundary prescribed): linear field exact for Tet4 and Tet10 to 1e-9; pure bending (a quadratic field, zero body force) exact for Tet10 to 1e-9 with the recovered corner stress equal to `Eκz` and ZZ below 1e-6 percent, visibly not for Tet4;
  - free thermal expansion is the exact stress-free stretch (1e-10); self-weight reaction equals `ρVg` (1e-10);
  - cantilever `6x1x1`, `P = 1`, `E = 1000`, `ν = 0.3` (Kuhn split, 6 tets per cell), tip against SciPy to 1e-8 and Timoshenko (κ = 0.85, 0.8824):

    | cells | Tet10 tip | Tet10 error | Tet4 tip | Tet4 error |
    |---|---|---|---|---|
    | 6x1x1 | 0.8468 | 4.0 % | 0.2008 | 77 % |
    | 12x2x2 | 0.8665 | 1.8 % | 0.4459 | 49 % |

  - modal (3 lowest, tolerance 1e-6) against SciPy `eigsh` on all four meshes; Tet10 first bending 0.1405 Hz against Euler-Bernoulli 0.1419 Hz (-1.0 %), Tet4 0.1809 Hz; clamped-free column buckling within 5 % of Euler;
  - ZZ energy equals the external work for both orders; Tet10 ZZ error below Tet4 on the same mesh; `adaptive_size_points` and `rebuilt_tetrahedron` accept Tet10.
- `semio-s-fem-formulation` 13/13 (3 new: `gauss_tet` exactness by monomial moments with closed-form integrals, `shape_tet10` Kronecker, partition and derivative checks, unsupported order panics).
- `semio-s-fem-mesh-derived`: 15 of 16 pass (3 new). The failing `surface_tests::complete_portable_region_surface_corpus` needs a repo-provided output path and fails without my change (environment, not related).
- `semio-s-fem-static` 66/66, `semio-s-fem-elements3d` 7/7 (unchanged).
- Language-agnostic test: the fixture JSON plus the oracle script are the language-neutral contract; any implementation (TS, Python) can load the fixture and must reproduce the matrices.

## What the 3D plugin needs (not edited here)
1. Schema: `S3/🧬️schema/🏗️structure/🦀️.rs:490` `FemMeshSettings::violation` refuses non-linear order; remove the refusal, flip `quadratic_order_is_refused_until_the_tet10_exists` (`…/🧪️tests/🔬️unit/🦀️.rs:50`) to "admitted", change the manifest label (`…/✏️editor/📋️manifest/🦀️.rs:150`) to linear or quadratic in en and de, and mirror in rs/json/graphql/proto/ts/fixtures as for `ContourScalar`.
2. Mesher: `extrude_solid` (`P3/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs:145`) keeps only `Cell::Tet4` (`filter_map`, wildcard drops the rest). After `split_to_tets`, call `semio_s_fem_mesh_derived::to_tet10` when `controls.order == Quadratic`, keep `Cell::Tet10`, give `SolidMesh` a `tets10: Vec<[u32; 10]>` (or an enum), use `boundary_faces6` for the surface. `NodeMerger` merges by coordinate, so the midside nodes of touching solids in one group already weld. Order stays one document setting (a Tet4/Tet10 mix is non-conforming). Add a `quadratic_mesh_element_budget` and re-measure the House budgets (a Tet10 mesh has `V + E` nodes, about 7x the nodes per tet of a Tet4 mesh at the same element count).
3. Model build: emit `Tet10 { id, nodes: [String; 10], e, nu, density }` (nodes in the VTK order above); face traction through `Tet10::face_load(positions, [corner; 3], traction)`; `solid_face_triangles`/`face_traction_loads` (line ~829/844) need the 6-node faces from `boundary_faces6`.
4. Cold paths: `fem3d_element_result_json` and the contour code handle `ElementResult::Solid` already; a Tet10 reports 4 gauss entries instead of 1, check consumers that read `gauss[0]` only.
5. Mounted route: the solver view fixes 4 nodes per solid (`SolidTet`, `SolidTetMass`, `SolidTetCommit`, `SolidOwnersReserve`, `ElementStart/End/Commit`): widen to 10 as ws6 did to 6. The stress stage `solve-and-recovery-stages/🦀️.rs:180` has `let Elements::Tet4(…) = element else`; add a Tet10 arm with `Tet10::mounted_recover_stress` (returns the 4 point stresses, allocation-free). Mass, stiffness, geometric and thermal cells exist as allocation-free `mounted_*` hooks. The live deformed view should subdivide each Tet10 into 8 Tet4 (4 corner tets plus the 4 of the octahedron).
6. Adaptive: `zz_error_of_displacements` and `adaptive_size_points` accept Tet10; `rebuilt_tetrahedron` is the mounted-estimate copy helper.

## Findings and limits
- The Tet10 consistent nodal loads of uniform body forces have negative corner weights (`-V/20`); this is correct, not a bug.
- Residual check of a patch with prescribed displacements and no loads is relative to a near-zero right-hand side: those two tests use `residual_limit = 1e-3`; the field itself is asserted to 1e-9.
- The 4-point stiffness rule is exact only for straight-sided elements. A curved Tet10 (moved midside nodes) would need the 14-point rule for stiffness and thermal loads; not wired because no mesher produces one.
- Uniform end traction with a fully clamped end differs from Timoshenko by the 3D clamping effect (about 2 % at 12x2x2), the mesh-converged limit is therefore a little under 0.8824.
