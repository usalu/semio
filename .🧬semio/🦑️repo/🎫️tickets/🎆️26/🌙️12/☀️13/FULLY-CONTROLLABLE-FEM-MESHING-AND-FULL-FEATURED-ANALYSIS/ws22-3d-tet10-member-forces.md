# 🔟️ ws22: Tet10 in the 3D plugin and mounted member-force recovery (2026-12-14)

Part A and C of `ws20-tet10-and-mounted-adaptive-plan.md` on top of the engine work of `ws21-tet10.md`. Lane `m3` (3D) and `m2` (2D), `-j 4`, native. Scripts: `ws22-ct.sh` (cargo driver), `ws22_edit.py` (line-ending safe patcher).

Status of every run is at the end of this file.

## 1. Tet10 in the 3D plugin

### Schema and editor (schema first)
- `🧬️schema/🔣️.json` and `📸️snapshot/🔣️.json`: `order` admits `quadratic`, English and German labels `Quadratic (Tri6 / Tet10)` / `Quadratisch (Tri6 / Tet10)` and a new description.
- `FemMeshSettings::violation` (`🧬️schema/🏗️structure`) no longer refuses quadratic order; the test is now `both_element_orders_are_admitted`.
- Editor: the mesh panel offers `["linear", "quadratic"]` like 2D (`📌️panels/🕸️mesh`), the manifest argument text of `setMeshSettings` names both orders, `set-mesh-settings` admits `quadratic`.

### Cold path (`⚙️engine/🧊️3d/🕸️meshing`)
- `SolidMesh` gains `tets10` (ten-node form of `tets[i]`, same element id `{solid}_c{i}`) and `midsides` (corner pair to midside point). Under quadratic order `points` and `node_ids` end with the midside points; `tets`, `boundary_tris`, the scene and the exports keep the corner mesh (a straight-sided Tet10 fills its corner tetrahedron, as ws6 did for Tri6).
- `extrude_solid` promotes with `semio_s_fem_mesh_derived::to_tet10` after the Kuhn split when `mesh.order` is quadratic. `NodeMerger` welds the midside nodes of touching solids by coordinate.
- `resolve_geometry` emits `Tet10` elements; `translate_loads` lowers face, area and point loads on them. `triangle_shares` gives the row sums of a six-node face (corner 0, each midside a third of the area): a uniform traction and a uniform distributed spring both stay exact. Point loads use `Tet10::point_load`; thermal and self weight come from the element.

### Mounted path (`✏️editor/🧵️session/🎞️visual-job`)
The mounted mesh is built by a cursorized stage machine from the footprint triangulation and the layer levels; nothing is allocated per tetrahedron. A Tet10 needs midside nodes shared between neighbours and between solids, so:
- Every lattice edge of the Kuhn tetrahedralisation has a closed-form slot (`mid_slot`): vertical edges `P·L`, horizontal footprint edges once per level, side-quad diagonals once per layer, a footprint edge slot being `3·triangle + side` of the first triangle that carries the edge. The slots live in the existing `solid_node_analysis_indices` owner after the lattice nodes (no new owner), `usize::MAX` marking an unmade node.
- New stage `SolidTetMid`: one edge per unit; an existing slot is reused, otherwise any model node at the edge midpoint (a node of a touching solid) or a new node `{solid}_x{slot}` is created. After six edges the `Tet10` is built; `SolidTetMass` lumps it by HRZ (corner `ρV/32`, midside `7ρV/48`, positive and summing to `ρV`).
- Reservation counts the exact midside nodes (`P·L + (P + T − 1 + holes)·(2L+1)`), and `SolidMeshBegin` divides the node budget by `8L + 4` per footprint point under quadratic order so the capacity guards fire before the node slots run out.
- Loads: area and face walks take six units per triangle (three corners with no share, three midsides with a third); face supports use the same shares for restraint and spring lumps; self weight uses the exact consistent rows (`-V/20`, `V/5`), thermal rows `Tet10::mounted_thermal_load_row`, point loads `Tet10::point_load`; midside nodes of retained solids come from `lattice_mid` / `quadratic_tet_nodes`.
- Stress recovery: a Tet10 arm (`mounted_recover_stress`, new `mounted_recover_stress_thermal` in the engine element) averages the four point von Mises values, volume-weighted over all ten nodes like the cold `nodal_averaged_scalar`.
- Stage enum: `SolidTetMid` after `SolidTet`; `ReserveMemberResults`, `RecoverMemberElement` (see 2).

## 2. Mounted member-force recovery

Shared engine type `MemberForce` in `semio-s-fem-model` (`Bar { n }`, `Beam { stations: [BeamStation; 11] }`, `MemberForce::of(&ElementResult)`); `VecD` is re-exported from the model crate for the element contract.

### 3D
- New stage `RecoverMemberElement` after the node scalars and before `RecoverStressElement`, one member per unit: `recover` / `recover_thermal` of the cold bridge over the member's global displacements.
- Loads are recorded where they are applied: `record_member_load` (called when `ResolveMemberNode` found both ends) adds `source_factor · w` to `member_udl[member]` and `source_factor · α·ΔT` to `member_thermal[member]`. Self weight is not added to the recovered UDL, exactly as the cold `recover_elements` takes only the explicit member loads.
- Owner `member_results: PagedSlots<MemberForce, 128>` reserved by `ReserveMemberResults` (fault `fem3d.numerical-member-result-capacity`), released by close lane 22 together with `node_values`; `terminal_is_empty` checks it. Reader: `Fem3dNumericalChild::member_force(index)`.

### 2D (`◻️2d/…/🧵️session`)
The same gap existed. `MountedLoadBuild` records `member_loads` per member at the end of `ElementLoads`; `MountedLoadBuild::member_force` recovers one member from the CSR build and the PCG; new `MountedStage::RecoverMembers` (appended last, so the progress ordinals stay) runs after `RecoverReactions`; `member_forces` is released with the adaptive buffers in close phase 9, `member_loads` in the load build's own close.

## 3. Tests

### Cold (`semio-s-artifact-fem-3d-engine`, module `tet10_tests`, files `🧪️tests/🔟️tet10`)
- `a_quadratic_document_meshes_to_ten_node_tetrahedra_that_share_their_midside_nodes`: one midside node per distinct edge, at the edge midpoint, `Tet10` elements only, the corner tetrahedra are the linear ones.
- `consistent_face_loads_and_the_clamp_balance_exactly…`, `self_weight_and_an_area_load_reach_the_clamp…`, `a_quadratic_point_load_and_a_face_spring_are_consistent`: reactions equal the applied traction, `pA + ρgV`, the point force (1e-9); a sprung face moves `σ/k` at every node (1e-6).
- `a_quadratic_clamped_block_beats_the_linear_one_against_beam_theory`: 3x1x1 block, 2 layers, size 1.0, tip load against Timoshenko 0.11736: Tet4 0.05436 (error 53.7 %), Tet10 0.11245 (error 4.2 %).
- `a_quadratic_clamped_block_rings_near_the_euler_bernoulli_frequency…`: first frequency Tet4 0.4852 Hz, Tet10 0.3810 Hz, Euler-Bernoulli 0.4013 Hz (Tet10 -5.1 %).
- SciPy cross-check `the_assembled_quadratic_model_reproduces_the_committed_scipy_solve`: the fixture `🧪️tests/🧫️fixtures/🔟️tet10/🔣️.json` holds the 69-node, 24-element mesh the plugin builds for a clamped 2x1x1 block under a face traction and the displacements of an independent SciPy solve (`🐍️.py`: monomial-inverted shapes, collapsed 4x4x4 Gauss rule, `spsolve`; NumPy 2.5.4, SciPy 1.18.1). The test checks the engine mesh is the same point set and the engine displacements equal SciPy's to 1e-8 of the largest. Regeneration: `SEMIO_TET10_DUMP=<file> cargo test dump_the_quadratic_model -- --ignored`, then `python 🐍️.py <file>`. The fixture is the language-agnostic contract.
- Result: 7 tests (6 + the ignored dump); the whole engine suite passed (86 of 87, the 87th, another agent's `the_adaptive_loop_through_the_thickness…`, was killed while still running after 10 minutes).

### Mounted 3D (`editor-visual-job`, `🧪️tests/🌡️loads-supports`), mounted against cold to 1e-8 of the largest value
`a_mounted_quadratic_block_meshes_to_ten_node_tetrahedra…` (node count equals the cold mesh), `…under_face_tractions…` (top and side wall, clamped base face), `…under_an_area_load…`, `…under_a_point_load…`, `…under_self_weight…` (against `fem3d_solve_all`), `…under_heat_and_a_face_spring…`, `…contours_the_cold_nodal_von_mises_and_lumps_a_positive_total_mass` (von Mises at every shared node to 1e-6, HRZ mass positive and `ρV` per axis), `…clamped_beam_block_matches_the_cold_bridge_and_beats_the_linear_one`, and `a_mounted_skew_frame_and_bar_recover_the_member_forces_of_the_cold_bridge` (two frames with roll, a bar, member loads and member heat: axial force and all eleven stations equal the cold `recover_elements` to 1e-8). 28 of 28 tests of the file pass.

### 2D
`mounted_member_forces_match_the_cold_recovery` (`◻️2d/…/🧵️session/🧪️tests`): beam, bar and a second beam under member load, member heat and a nodal load; mounted `MountedLoadBuild::member_force` equals the cold result to 1e-9. Passes. The rest of the session lib: 53 of 54 passed; the one failure (`resolve_reports_progress_frames_at_most_once_per_interval`) asserted the stage ordinal against the last stage and was already being edited by the 2D agent (`MountedStage::RecoverMembers` is appended last, ordinals unchanged).

### Other crates re-run
`semio-s-artifact-fem-3d-model` (structure laws 9/9, schema JSON now lists both orders), `-editor` `editor_app_2 set_mesh_settings` 6/6, `-editor-panels` 26/26 (the order row offers both), `-editor-visual-job` lib without the House tests: all pass except the in-flight `…the_mounted_loop_meshes_and_estimates_pass_by_pass…` of the adaptive agent, which passes on its own (1/1) once their edit settled.

## 4. Engine changes this needed (beyond ws21)
- `semio-s-fem-analyses-model`: `MOUNTED_ELEMENT_STIFFNESS_BYTES` (two pages) and `reserve_exact_bounded`; the mounted element build capped the local stiffness at one page (4 096 bytes, 22 DOFs), a Tet10 needs 7 200. Only the stiffness of one element is affected.
- `semio-s-fem-elements3d` Tet10: `mounted_recover_stress_thermal`.
- `semio-s-fem-model`: `MemberForce`, `VecD` re-export.

## 5. Findings and limits
- A shared test exe held by another agent's long run blocks linking (`link.exe` 1104) and the cargo lock queues for tens of minutes; the 3D checks ran on a private lane `m3b` (deleted at the end), the shared `m3` was untouched.
- Mounted midside lookup scans the model nodes for a node at the edge midpoint (cross-solid welding), O(nodes) per new midside node, the same complexity as the existing lattice node lookup. The House stays linear; a quadratic House needs the budgets re-measured (a Tet10 mesh has about `8L + 4` nodes per footprint point against `L + 1`); `SolidMeshBegin` already uses that factor for its capacity guard.
- The cold mesh budget (`budget_scale`) counts tetrahedra, not nodes, so a quadratic document has no node-aware cold budget yet.
- Spring and traction lumping on a six-node face use the row sums of the consistent matrix (corner 0, midside a third); a face spring then acts on the midside nodes only, which keeps uniform fields exact (HRZ weights gave a 1.1 % error).
- Cold `fem3d_solve` (single case) ignores `selfWeight`; only `fem3d_solve_all` applies it, so the self-weight law compares against `fem3d_solve_all`.
- Not done: the editor offers the element-order row, but the live deformed view still draws the corner tetrahedra (eight Tet4 per Tet10 would follow the midside nodes).
