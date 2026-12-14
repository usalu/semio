# Workstream 10: conforming meshes across regions and solids

## Defect
Every region (2D) or solid footprint (3D) was meshed alone, so touching bodies shared no boundary vertices and were structurally disconnected.

## Engine (`semio-s-fem-mesh`)
- `MeshBuild::conforming(&[MeshRegion])` / `mesh_regions` mesh all regions in ONE constrained Delaunay domain. `MeshBuild::new` / `mesh_domain` are the one-region case (same results as before).
- New pre-pass `🔗️interfaces`: all region loops are registered into one vertex set (tolerance `1e-9 * extent`), cut at proper crossings and at every vertex lying on them (T-junctions, anchors, loads, supports), then deduplicated into pieces. A shared piece is discretised and recovered once, with the size `min` of the fields of every region whose closure contains it.
- Triangles are classified by region sets (parity per region flood fill), so overlapping regions share the triangles of the overlap and the refinement size is the min of the covering regions. Ruppert splits an interface edge once, for both sides.
- Outcomes are per region, vertices shared by coordinate (bitwise equal); smoothing runs on the union with interface vertices fixed.
- `MeshControls.anchor_points`: always vertices when inside or on a domain (document nodes, hence bars, beams, supports, loads). `MeshBuild::take_region_outcome`, `boundary_points`, `PlanarDomain::contains`, derived `extrude_tri_mesh_levels`.
- Tests: 12 new (adjacent, T-junction, crossing, overlap, anchors, min size at the interface, stepped equals one-shot, spade CDT cross-check of the union, language-agnostic fixture `🧪️tests/🧫️fixtures/🔗️conforming-mesh.json`); 45 mesh tests pass.

## 2D
- `mesh_regions(doc)` (cached) meshes all regions together; `mesh_region` selects one. `NodeRegistry` (tolerance `NODE_MERGE_TOLERANCE = 1e-6`) gives one node per position across document nodes and regions, used by the model build and the preview alike (same ids).
- Mounted session: `PrepareDomain` builds ONE conforming `MeshBuild` of all regions from the snapshot (budget `mesh.maxElements` clamped to the free model capacity); each region takes its outcome in turn; the domain admission machinery and its close phase were removed. The model build merges region points with every model node within `NODE_MERGE_TOLERANCE`.
- Tests (engine): two rectangles under tension equal the union rectangle exactly (boundary-only mesh, patch test, 1e-9) and within 2% refined; T-junction stem equals the one-piece tee within 2%; a bar on a region edge shares the continuum node; preview ids equal model ids.

## 3D
- `solid_groups`: solids of the same axis whose ranges and footprint boxes touch form a group meshed as one conforming footprint set. `SolidPlan`: groups, levels, anchors. Levels per solid are the union of the layer offsets of its group, the offsets of document nodes in its footprint and imprinted offsets, so stacked and side-by-side solids meet in the same nodes.
- Different axes cannot share a footprint mesh: each solid imprints its boundary vertices at all levels onto the solids it touches (anchors on caps, anchor plus level on lateral faces), up to 4 rounds. Vertices of one side on the interface become vertices of the other; the Ruppert interior vertices of a cap and later boundary splits are not imprinted and hang on the other face (not tied).
- Mounted 3D session: one `MeshBuild` per group, outcomes taken per solid, levels from the plan (`solid.layers` replaced by levels everywhere in the model and load stages).
- Tests: two stacked blocks equal one block (1e-9), raft plus slab share nodes and triangles, side by side different layers share every node, halves in tension equal the union (patch test 1e-9), a node inside a solid adds its level, groups, cross-axis wall on slab.

## Limits
- Cross-axis interfaces are vertex-matched, not face-conforming (see above). A fully conforming cross-axis mesh needs locked structured patches in the caps.
- The element budget `mesh.maxElements` now bounds the union of all regions of a group, not each region.
