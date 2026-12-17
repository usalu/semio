# ws20: Tet10, mounted 3D adaptive, mounted member forces, cross-axis lateral conformity (2026-12-14)

Read-only design audit. No source file was edited and no build or cargo command was run. Inputs: the ws6, ws10, ws13-m and ws18 reports, and the code read in place. There is no ws16 report in this ticket folder; ws15 is the 2D green-run report.

Path shorthand: `E` = `✏️s/🔨️modules/🏗️fem/⚙️engine`, `P3` = `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d`, `S3` = `P3/🏅️standards/🔖️1/🪆️subsets/🌐️any`, `MS` = `S3/✏️editor/🧵️session/🎞️visual-job`.

## Verified current state

- The 3D schema refuses quadratic order: `S3/🧬️schema/🏗️structure/🦀️.rs:490` (`FemMeshSettings::violation`), with the test `quadratic_order_is_refused_until_the_tet10_exists` at `.../🧬️schema/🏗️structure/🧪️tests/🔬️unit/🦀️.rs:50`. The manifest label at `S3/✏️editor/📋️manifest/🦀️.rs:150` says "quadratic follows with Tet10".
- The 3D meshing maps the order into `MeshControls.order` (`P3/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs:232`), but `extrude_solid` (line 145) only ever produces Tet4 through `split_to_tets`. A quadratic request would silently mesh linear today.
- `E/🕸️mesh/🧬️derived/🦀️.rs`: `Cell` has `Wedge6`, `Hex8`, `Tet4` only (line 45). Quadratic promotion exists only for triangles, `to_quadratic` in `E/🕸️mesh/🧮️quality/🦀️.rs:81`, with `mid_index`.
- Tet4 is `E/🧱️elements3d/🧱️solids/🦀️.rs:93`. `Elements` enum: `E/⚖️static/🦀️.rs:48`.
- ZZ: `zz_error` (`E/🧮️analyses/🎯️zz-error/🦀️.rs:50`), `tetrahedron_element_error` (line 112), `zz_error_of_displacements` (line 134). Nodal stress recovery for tets is `recover_tetrahedron_nodal_stress` (`E/🧮️analyses/🪞️stress-recovery/🦀️.rs:147`), corner nodes only.
- Cold member recovery: `recover_elements` (`E/🧮️analyses/🦀️.rs:446`) gathers global DOFs per element, applies member UDL and thermal strain, calls `recover` / `recover_thermal`, and returns `ElementResult::Bar{n}` or `Beam{stations}` for Bar3/Frame3 and `Solid{gauss}` for Tet4. The JSON export is in `S3/✏️editor/🔌️json-io-and-arg-helpers/🦀️.rs:17-27`.
- Mounted 3D: `MountedState::new` creates `numerical: Some(Box::new(Fem3dNumericalChild::new()))` once (`MS`'s parent `…/✏️editor/🧵️session/💼️mounted-state/🦀️.rs:44`). The child is dropped after its close ladder (`…/💼️mounted-state/🦀️.rs:192-197`, `numerical = None`). The snapshot is kept in `self.snapshot` and reused by `numerical.step(snapshot, …)` (line 88-90).
- Mounted 3D stage enum: `MS/🧮️solver-view/🦀️.rs:162-252+`. It has `RecoverReaction`, `RecoverStressElement`, `PublishStressScalar`, `Envelope`, and no adaptive stage and no member-recovery stage.
- Mounted 2D reference: `MountedStage::AdaptiveEstimate` and `AdaptiveRetire` (`◻️2d/.../✏️editor/🧵️session/🔁️mounted-state-step/🦀️.rs:172-173`). Retire resets the stage to `PrepareDomain` (`.../🧹️mounted-state-close/🦀️.rs:103`). The estimate uses `rebuilt_triangle` (`E/🧮️analyses/🪞️stress-recovery/🦀️.rs:174`).

## A. Tet10 quadratic tetrahedra

### Files and functions
1. New `E/🧱️elements3d/🔟️tet10-quadratic/🦀️.rs`, mirroring `E/📏️elements2d/🔺️tri6-quadratic/🦀️.rs`. Constants `TET10_NODES = 10` and the edge table. Shape functions from barycentric `L_i`: corners `N_i = L_i(2L_i - 1)`, midside `N_ij = 4 L_i L_j`. Gradients by the chain rule through the Jacobian, as Tet4 does. Element `Tet10 { id, nodes: [String; 10], e, nu, density }` implementing `Element`: `stiffness_global`, `mounted_stiffness_cell`, `mass`, `geometric_stiffness` and `mounted_geometric_stiffness_cell`, `recover`, `recover_thermal`, `thermal_nodal_loads`, `mounted_thermal_load_row`, `face_load` (6-node face), `point_load` (Newton inverse map, as `Tri6Lst::natural_coordinates`).
2. Quadrature in `E/➗️formulation/🦀️.rs`: add `gauss_tet` rules.
   - Correction to the brief: a 5-point rule is degree 3. The mass integrand is degree 4, so 5 points are not exact for mass. Use the 4-point degree-2 rule for stiffness, geometric stiffness and thermal loads (their integrands are degree 2 with linear B). Use a positive-weight degree-5 rule with 14 points (Walkington) for mass. An 11-point Keast degree-4 rule has a negative centroid weight and is the fallback. The oracle must confirm exactness on monomials, not the rule as recalled.
3. Mesh: `E/🕸️mesh/🧬️derived/🦀️.rs`: add `Cell::Tet10([u32; 10])` and `pub fn to_tet10(mesh: &VolumeMesh) -> VolumeMesh`. Midside nodes come from an edge map keyed by sorted endpoint pairs, exactly the `mid_index` pattern in `🧮️quality`. Add `boundary_faces6` for 6-node faces.
4. Wiring in `P3/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs`: in `extrude_solid` (line 145), after `split_to_tets`, call `to_tet10` when `controls.order == Quadratic`. `SolidMesh` gets a `tets10` field, or `tets` becomes an enum. `NodeMerger` (line 53) already merges by coordinate with a synthetic id, so midside nodes shared by touching solids of one group match. Order stays a document-level setting, as ws6 found for Tri6: a Tet4/Tet10 mix is non-conforming.
5. Schema-first: remove the refusal at `S3/🧬️schema/🏗️structure/🦀️.rs:490`. Flip its test to "quadratic order is admitted". Update the manifest label (`…/📋️manifest/🦀️.rs:150`) to "linear or quadratic" in English and German. Mirror the change in the rs, json, graphql, proto, ts and fixture files that carry `ElementOrder`, as ws18 did for `ContourScalar`.
6. Engine enum: `E/⚖️static/🦀️.rs:48`: add `Tet10(Tet10)`. Update every `match` on `Elements` in the static and analyses crates.
7. ZZ for Tet10: `recover_tetrahedron_nodal_stress` returns values at all 10 nodes (stress is linear per element, so the recovered field is linear across the patch). `tetrahedron_element_error` samples with the 4-point rule (the stress-squared integrand is degree 2 for linear stress). Add `rebuilt_tetrahedron` next to `rebuilt_triangle` (`stress-recovery` line 174) for the mounted path.
8. Mounted (`MS`): the solver view fixes 4 nodes per element (`ElementStart`, `ElementEnd`, `ElementCommit`, `SolidTet`, `SolidTetMass`, `SolidTetCommit`, `SolidOwnersReserve`). Change those owners to `[_; 10]`, as ws6 did to `[_; 6]`. The live deformed view subdivides each Tet10 into 8 Tet4 for display (corner tets plus the octahedron split into 4), as ws6 did with its four sub-triangles.
9. Budget: add a `quadratic_mesh_element_budget` analogue beside `mesh_element_budget` in `P3/⚙️engine/🧊️3d/🕸️meshing`. Measure the node and tet growth on the House before fixing the constant. The House solve, close and heap budgets in the ws10 test set will all need re-measuring.
10. Face loads: `solid_face_triangles` (line 829) and `face_traction_loads` (line 844) need 6-node face quadrature for consistent traction. Area and self-weight rows follow the Tri6 consistent pattern.

### Tests
- Language-agnostic fixture `🧪️tests/🧫️fixtures/🧊️tet10/…json` generated by a NumPy and SciPy oracle `🧪️tests/🧊️tet10/🐍️.py`. Monomial Vandermonde inversion for the 10 shape functions, and a collapsed high-order rule for the integrals, as the Tri6 oracle did.
- Engine module `accuracy_tests::tet10` in `semio-s-fem-analyses`: K, M, Kg, consistent loads of a skewed tet to 1e-10; rigid-mode and total-mass identities; a patch test on a distorted block (linear and quadratic fields exact to 1e-9); a cantilever tip against the NumPy/SciPy solve to 1e-9.
- ZZ: element and total error against the oracle for an L-shaped and a brick mesh, to 1e-7 (same as the ws18 Tet4 test).
- 3D plugin: mounted Tet10 block versus cold `fem3d_solve` to 1e-6 of the largest displacement, as `mounted_quadratic_region_matches_the_cold_solve_through_the_whole_pipeline` does in 2D. Also a test that `quadratic_order_is_refused` no longer holds and a quadratic mesh contains `tets10`.

## B. Mounted 3D adaptive loop with a per-pass child restart

Current blocker: the numerical child is a single ~70-stage machine built once in `MountedState::new`, and dropped only at close.

### Restart design
1. State: add `adaptive: Option<Fem3dAdaptiveStatus>` and `refinement: Vec<SizePoint>` to `MountedState` (`…/💼️mounted-state/🦀️.rs`, struct near line 10-25), mirroring the 2D `Fem2dAdaptiveStatus` fields (enabled, pass, limit, target, history, stop). Keep `snapshot` as it is: each pass reuses the same `SnapshotRead`.
2. Child factory: add `Fem3dNumericalChild::new_pass(refinement: &[SizePoint])` storing the refinement. Its mesh and model stages call the existing refined entry points: `SolidPlan::new_refined` (`P3/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs:472`), `footprints_refined` (line 565), `solid_mesh_controls_refined` (line 186), and the `resolve_geometry_refined` / `mesh_solids_partial_refined` pair. Verify that the mounted child currently calls only the unrefined variants.
3. Retire, per pass: close the current child through its own ladder, the same loop as `…/💼️mounted-state/🦀️.rs:192-197`, until `terminal_is_empty()`. Then `numerical = Some(Box::new(Fem3dNumericalChild::new_pass(&refinement)))` and `numerical_done = false`. Keep `current` (the displayed lease) alive until the converged pass publishes, so the view does not flicker. Only the numerical owners retire per pass. The 2D close also retires the visual owners.
4. Budget: the pass budget is the free model capacity, as 2D `PrepareDomain` does. `mesh.maxElements` is clamped to the free slots. A refined pass that exceeds the reserved node or element slots faults with the existing `fem3d.numerical-*-capacity` codes. The `MaxElements` stop of `adaptive_decision` must fire before that fault.
5. Stages: add `AdaptiveEstimate` after `RecoverStressElement` and `PublishStressScalar`, and `AdaptiveRetire` after it. Append both to `Fem3dNumericalStage` (`MS/🧮️solver-view/🦀️.rs:162`) at the end, so the existing progress ordinals stay. The estimate builds a model of rebuilt Tet4 elements with the PCG displacement slots (`rebuilt_tetrahedron`), runs `zz_error_of_displacements` (`E/🧮️analyses/🎯️zz-error/🦀️.rs:134`) and `adaptive_decision`. Not converged means `AdaptiveRetire` starts the next pass; converged means the stage sequence ends normally.
6. Progress and cancel: progress per stage and per PCG iteration, as in the 2D mounted path. Cancel mid-pass or mid-retire closes through the normal close ladder, as 2D does.
7. Limit: the live visual buffer faults on refined meshes of about a thousand elements (ws18, 2D). Expect the same in 3D; the retire path must not hold two visual buffers at once.
8. Test: mounted and cold loops agree pass by pass (element count and ZZ percent, as the 2D mounted test checks); cap honoured; cancel retires every owner (`…/🧪️tests/🔬️unit`).

## C. Mounted member-force recovery

What cold does: `recover_elements` (`E/🧮️analyses/🦀️.rs:446`) runs over all analysis elements, gathers each element's global DOF values, applies its member UDL and its thermal strain, and calls `recover` or `recover_thermal`. Bar3 and Frame3 return `Bar{n}` or `Beam{stations}` (`E/🧱️elements3d/🌉️bars-and-frames/🦀️.rs:103-122` and `456-487`).

What mounted lacks: the mounted child creates Bar3 and Frame3 (`MS/🧱️model-step/🦀️.rs:653-655`) and assembles their loads (`ApplyMemberScalar`, `ResolveMemberLoad`, `ApplyMemberThermal`, `ApplySelfWeightMember`). It recovers reactions and solid stress only. There is no member recovery stage.

Plan:
1. New stage `Fem3dNumericalStage::RecoverMemberElement`, placed after `RecoverReaction` and before `RecoverStressElement`, in `MS/🪜️solve-step/🍓️staged-step/🧮️solve-and-recovery-stages/🦀️.rs` (`step_recover_reaction` is at line 107). It walks the Bar3 and Frame3 elements by an element cursor, as the stress stage does at line 171.
2. Per element: gather the local DOF vector from the same PCG displacement slots the stress stage reads (line ~197). Take the member UDL from the snapshot by element id, as `ResolveMemberLoad` does. Take the thermal strain from a per-element slot set by `ApplyMemberThermal`. Call `recover` or `recover_thermal`.
3. Storage: a new owner `member_results` sized to the member count. Reserve it in `ReserveElements`, with a capacity fault `fem3d.numerical-member-result-capacity`. Add a close rung in `MS/🥦️close-ladder` after the stress rung, and update `terminal_is_empty`.
4. Publish: the values reach the readout through the result JSON, as the cold `fem3d_element_result_json` does. No contour is needed.
5. Test: extend the existing `member thermal on a skew frame` test in `MS/🧪️tests/🌡️loads-supports/🦀️.rs`. Assert mounted `n` and `stations` equal cold `recover_elements` to 1e-7 of the largest value, for a frame with a UDL and member thermal.
6. Shared gap: the 2D mounted session has no member recovery either (`◻️2d/.../🧵️session`). The same stage shape can be mirrored there.

## D. Cross-axis lateral face conformity

Facts:
- `solids_may_touch` (`P3/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs:382`) requires the same axis, so solids of different axes are never grouped.
- Cross-axis contact is handled only by vertex anchors from the imprint round in `SolidPlan::new_refined` (line 472-520). The imprint takes end-cap points only.
- Lateral contact faces therefore share no triangles. ws10 tried imprinting every lateral face, and the House grew from 12 000 to 150 000 nodes, so that was rejected.

Options:
- D1 (recommended): contact-local locked patch.
  1. Detect cross-axis lateral contacts: side walls (face index 2 and up) of solids on different axes whose planes coincide within `NODE_MERGE_TOLERANCE` and whose overlap has positive area.
  2. Build a structured grid G on each overlap rectangle, with spacing from the smaller of the two size fields and levels from both solids' layer offsets.
  3. Add G's boundary points as anchors on both footprints, and G's levels to both solids' level sets. This limits the node growth to the contact area and not the whole wall.
  4. In `extrude_solid` (line 145), split quads that lie inside a contact rectangle with a diagonal chosen by a side-independent rule on the four corner coordinates (for example the lexicographically smallest corner). Both solids then produce identical triangles on the shared wall.
  5. Tests: two blocks of different axes under tension equal one block to 1e-9 (patch test); triangle sets of the shared wall are equal from both sides; House node growth stays within a stated bound.
- D2 (fallback): tied couplings across the contact (penalty springs between matched node pairs, using the `AxialSpring` element). This is an engine addition with no existing constraint solver, so it costs more and is only approximately conforming.
- D3 (status quo): keep vertex-matched interfaces and document them as non-conforming, as ws10 does.

Open risk for D1: the diagonal rule on the other solid's perpendicular wall must agree with the grid. That needs a test on a corner where three solids meet.

## Order of work
1. C (member recovery), smallest and independent of the mesher.
2. A (Tet10 element, mesh, schema, ZZ), using the ws6 test pattern.
3. B (mounted adaptive restart), which needs the 3D estimate path. Tet10 can follow later because `rebuilt_tetrahedron` mirrors the triangle version.
4. D1 (contact-local patch), which is independent of A to C.

## Unverified
- The 14-point mass rule and the 4-point stiffness rule are recalled, not checked. The oracle must confirm them.
- Node and tet growth for Tet10 and for D1 are estimates. Measure them on the House before fixing any budget.
