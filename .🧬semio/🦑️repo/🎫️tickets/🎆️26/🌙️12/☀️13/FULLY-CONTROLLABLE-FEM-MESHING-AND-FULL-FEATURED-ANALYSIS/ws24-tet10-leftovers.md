# 🔟️ ws24: Tet10 leftovers in the 3D plugin (2026-12-14)

Closes the "Not done" and "Findings" items of `ws22-3d-tet10-member-forces.md`. Lanes `m3` (3D) and `m2` (2D), `-j 4`, driver `ws22-ct.sh`.

## 1. Deformed view and contours draw Tet10 through the midside nodes
- `SolidMesh::surface_triangles` (`⚙️engine/🧊️3d/🕸️meshing`): the linear boundary triangles, or, under quadratic order, each six-node boundary face cut into four linear triangles (`a,ab,ca`, `ab,b,bc`, `ca,bc,c`, `ab,bc,ca`) through `midsides`.
- `fem3d_solid_mesh_entries` (`🎬️scene`) draws, deforms and colours these triangles; midside vertices take the midside node's own displacement and contour value. The same function serves the editor results windows and the cold viewer (`fem3d_scene_parts`).
- The mounted visual job (`📄️page-job`) draws a solid only as one proxy instance and the per-node field entries of the document's explicit nodes; it emits no solid triangles, so there is no mounted surface path to change. The editor results windows, which show the mounted solve, go through the scene function above.
- Test `a_quadratic_block_draws_four_triangles_per_face_through_the_displaced_midside_nodes` (scene unit tests): index count is `4 * 3 *` the corner faces, a linear solid keeps its triangles, every drawn midside vertex sits at `point + displacement` of its own node, and the edge midpoint carries its own deflection (0.0225) instead of the corner average (0.025). Scene suite 10 of 10.

## 2. Node-aware cold budget
- `budget_scale` and `estimated_tets` (`⚙️engine/🧊️3d/🕸️meshing`) weigh the tetrahedra by `node_weighted`: `(8L + 4) / (L + 1)` per tetrahedron under quadratic order (nodes per footprint point of Tet10 over Tet4, the factor `SolidMeshBegin` uses to size its node capacity), `1` for linear. The authored floor uses the same weight, so a document within its own layers stays as authored in both orders. `quadratic_order` is shared with `mesh_solids_partial_refined`.
- The mounted path builds its plan with the same `SolidPlan::new_refined`, so both paths take the same scale by construction.
- Test cold `the_budget_is_node_aware_so_a_quadratic_mesh_fits_the_linear_node_budget`: a 1 high slab at size 0.05, one authored layer, budget 100 000: the quadratic plan scales further than the linear one and its mesh has under twice the nodes of the linear mesh (not about six times).
- Test mounted `a_mounted_quadratic_block_near_the_budget_meshes_to_the_cold_nodes_and_matches_the_cold_bridge`: size 0.12, `maxElements` 4 000, plan scale above 1; mounted nodes equal cold nodes and the solve matches the cold bridge to 1e-8. It takes about 310 s (mounted stepping of a mesh near the budget), so it is the slowest test of the file.
- Note: an authored floor of one layer lets a Tet10 mesh carry about six times the nodes of the Tet4 floor; that is the "stays as authored" rule, not the budget.

## 3. 2D editor-session lib
`resolve_reports_progress_frames_at_most_once_per_interval` already asserts `frame[1] <= MountedStage::RecoverMembers as u8` (the 2D agent fixed it). The full lib run passes: 54 passed, 0 failed, 1 ignored (172 s) on lane `m2`.

## Status
Engine budget tests 2/2, scene 10/10, mounted near-budget 1/1, 2D editor-session lib 54/54 (1 ignored). Not re-run after this change: the full engine and mounted House suites (budgets and House fixtures belong to the other agent); the node weight only changes documents with quadratic order.
