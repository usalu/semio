# 🧱️ Workstream 1: Engine Mesher (done 2026-12-13)

`mesh_domain(&PlanarDomain, &MeshControls) -> Result<MeshOutcome, MeshError>` is in `✏️s/🔨️modules/🏗️fem/⚙️engine/🕸️mesh`.
- New folders: `🎯️predicates` (exact orient/incircle), `📏️size-field` (sources and gradation), `🧭️refinement` (Ruppert), `🧮️quality`, `🎛️controlled-mesh`.
- `MeshOutcome` carries `mesh` (Tri3), `quadratic` (Tri6), `quality`, `singularities` and `truncated`.
- The angle target is capped at 30° so refinement terminates. A source's `radius` is a flat zone at its size, then graded by the growth rate.
- In Refine mode, load and support points become mesh nodes.
- Tests: 18 new, and all 38 mesh tests pass. The `spade` constrained Delaunay cross-check matches to 1e-6°. The fixture is `🧪️tests/🧫️fixtures/🎛️controlled-mesh.json`.
- Performance: 89,635 elements in 173 ms in release.
- Limits:
  - The element budget cannot cut boundary discretisation.
  - Once a mesh is truncated, the angle target is no longer guaranteed.
  - Input angles under 60° can keep small triangles.
- The mounted 80-point/40-triangle caps block real meshes; workstream 3b replaces them.
