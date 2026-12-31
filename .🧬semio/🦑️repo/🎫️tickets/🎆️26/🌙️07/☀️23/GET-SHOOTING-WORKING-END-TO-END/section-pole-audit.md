# Spherical section near a stock pole

The mesh section can be absent while the certified sphere intersects the plane. On the positive side of the stock, the faceted body remains but has no section. On the negative side, all faceted faces can be removed, so ownership cannot be discovered from the clipped bodies.

`analyticSectionBodies` identifies an owner from clipped body faces and requires an existing section body. `cutFaces` iterates mesh section bodies and applies analytic replacements only. Therefore, a map entry alone cannot insert a missing section. Retain the original body and primitive ownership from the uncut model. Resolve the certified source before clipping, then support explicit insertion, replacement, and suppression of section bodies before styling and grouping. Avoid mutating cached section bodies or caching view-dependent refined union regions.

The placed spherical result emits the stock and cutters as separate meshes, potentially with different materials and layers. Preserve explicit stock slot and material provenance rather than selecting a surviving or arbitrary cutter face. Maintain source uniqueness, ownership isolation, and the existing unsupported instanced, deformed, mixed-body, and foreign-source safeguards.

A narrow certified pole path can insert a full stock disk when the plane lies strictly inside the analytic stock by more than tolerance, there is no mesh section, and every cutter is strictly disjoint from the plane by more than tolerance. A cutter tangent or within the uncertainty band must defer. The current cavity refiner requires coarse loops and its inscribed-sphere bound deliberately rejects pole slices, so this path needs a certified sampler rather than relaxing that corroboration. For general cutters, certify the full planar difference before insertion; distinguish no analytic answer from an explicitly empty result, which suppresses a coarse section.

Pass inserted sections through the same layer, material, grouping, hatch, clipping and occlusion pipeline. `viewCaps` checks material visibility and whether the camera sees the section; `viewLines` currently inserts section lines independently of those checks.

Verify both poles, stock tangency and exterior planes, cutter intersection and tangency, hidden and excluded materials, multiple bodies and foreign ownership, near-plane clipping, and unchanged ordinary mesh-backed section refinements.
