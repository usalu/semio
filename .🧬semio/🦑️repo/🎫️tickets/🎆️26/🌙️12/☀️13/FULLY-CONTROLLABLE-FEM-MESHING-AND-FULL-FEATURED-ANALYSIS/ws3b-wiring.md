# 🔌 Workstream 3b: wiring the controllable mesher into the apps

## What replaced the lattice kernel

- Engine `semio-s-fem-mesh` (`✏️s/🔨️modules/🏗️fem/⚙️engine/🕸️mesh`)
  - `MeshBuild` is the resumable form of `mesh_domain`: `new`, `step(budget)`, `progress()`, `take_outcome()`. Stages are boundary, refinement (chunked per `budget` operations), finish. Dropping it cancels. `mesh_domain` is `MeshBuild` run to completion.
  - `estimated_elements(area, size)` and `smallest_size_for_budget(area, max_elements)` drive the add and patch region refusals from the element budget.
  - Forced load and support points snap to the boundary (an ulp off a corner used to panic), and a zero angle target skips encroachment splitting, so a boundary-only mesh stays boundary-only.
  - Deleted: `triangulate`, `owned_triangulate`, `MeshOpts`, `MeshJob` (incl. preparation owners, edge authority, payload writer), the rectangle and slot helpers, their tests, fixtures and the TS verification (`verify-fem-mesh-preparation-owners`, `mesh/testing/edge-authority`). The crate has no runtime dependencies now.
- 2D engine: `region_mesh_controls(doc, region)` and `mesh_region(doc, region)` (cached by hash of domain and controls) feed `build_nodes_and_elements`, `fem2d_mesh_preview` and the exports. `MeshReport {quality, singularities, truncated}` rides on `MeshedRegion` and `RegionMesh`.
- 2D session: `MountedState.mesh` is a `MeshBuild` (256 refinement operations per step, fuel 1 per step, progress frame carries elements against budget during the Mesh stage). The per-region budget is `mesh_element_budget(mesh.maxElements, free nodes, free elements)`. Reports land in `Fem2dLiveVisual.mesh_reports` (`Fem2dRegionMeshReport`).
- 3D engine: `solid_mesh_controls`, `mesh_solid_footprint` (cached), `SolidMesh.{quality, singularities, truncated}`. 3D session: the same stepwise `MeshBuild` stage, reports in `Fem3dNumericalChild::mesh_reports()`.

## Open
- `MOUNTED_ANALYSIS_NODE_SLOTS = 4096` and `ELEMENT_SLOTS = 16384` remain the retained model capacity, so one mounted document tops out near 6 144 triangles even when `maxElements` is 50 000 (reported as `truncated`).
- 3D reads no `mesh` settings yet: `solid_mesh_controls` uses `meshSize` and defaults. Tri6 (`order: quadratic`) is computed by the mesher but not consumed by the assembly.
