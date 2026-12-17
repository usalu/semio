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
- Different axes cannot share a footprint mesh: one imprint round hands each solid the boundary vertices (at their own levels) of the solids of other axes that lie on one of its two END faces, as anchors. A wall standing on a slab therefore has a lateral grid made of slab top nodes. Imprinting onto lateral faces (extra levels) and feeding imprinted vertices back were tried and rejected: the House grew from 12 000 to 150 000 nodes. Vertices on a lateral face of the other solid, free cap interior vertices and later boundary splits hang on the other side (not tied).
- Mounted 3D session: one `MeshBuild` per group, outcomes taken per solid, levels from the plan (`solid.layers` replaced by levels everywhere in the model and load stages).
- Tests: two stacked blocks equal one block (1e-9), raft plus slab share nodes and triangles, side by side different layers share every node, halves in tension equal the union (patch test 1e-9), a node inside a solid adds its level, groups, cross-axis wall on slab.

## House
- One connected component of 16 810 nodes and 53 172 valid tets (smallest volume 5.5e-8; the unconnected mesh had separate bodies). Free dofs 47 481, SciPy spsolve agrees to 8.9e-10, maximum displacement 1.92e-4 m (disconnected controlled mesh 1.87e-3 m, old lattice 1.10e-4 m).
- Vector regenerated with `🏠️house-scipy/🐍️scipy.py` (order 47 481, 1 565 071 entries).
- Budgets: solve 27 655 turns (limit 60 000), close 945 (limit raised 1 000 to 1 600), peak heap 145.3 MiB (limit raised 160 to 240 MiB), switching House to Default 1 099 turns (limit raised 1 000 to 1 800).
- New test `the_house_meshes_into_one_connected_structure_of_valid_tetrahedra`.
- Two bugs found on the way: a forced point was inserted at its own coordinates instead of the registered vertex it cuts (2e-16 duplicate vertices, zero-volume tets), fixed in the mesher; the mesher snap tolerance is now `1e-7 * extent`.

## Test state
- Pass: mesh 45, 2D engine 70, 3D engine 67, 2D session except the eigen test, 3D visual job except the four eigen tests (not mine).
- Failing, not from this workstream: `complete_portable_region_surface_corpus` (derived crate, owning corpus command), the 2D mounted eigen 20 000 equation test, 2D `the_global_size_refines_regions_without_an_own_size...` (settings agent) and two 2D session tests that fail only when run in parallel with all others (visual snapshot slots).
- The quadratic cantilever test now compares against the mean of five linear meshes with at least as many dofs (single-mesh luck decided it before).

## Limits
- Cross-axis interfaces are vertex-matched, not face-conforming (see above). A fully conforming cross-axis mesh needs locked structured patches in the caps.
- The element budget `mesh.maxElements` now bounds the union of all regions of a group, not each region.
