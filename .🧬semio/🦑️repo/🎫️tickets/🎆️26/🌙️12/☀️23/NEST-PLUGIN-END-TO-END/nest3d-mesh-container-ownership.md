# Spatial mesh-container ownership

Mesh-container compilation previously cloned both authored mesh arrays into a temporary shape, then cloned the resulting `Solid` including its triangle vector, BVH nodes and samples into an `Arc`. It now reads authored slices directly and moves the constructed solid into the `Arc`. Shared mesh turning also avoids the intermediate unrotated triangle vector for all mesh solids. This reduces synchronous allocation and copying on the existing installed path; BVH construction, validation and retirement remain synchronous.

`spatial-model-preparation-check.py` exercises a fixture mesh container against the original `Solid::new` route, checking triangles, bounds, centroid, bitwise volume and containment; SQLite independently computes fixture volume. The driver also passes stepped model, cached reuse and cancellation assertions and the two focused native solid tests. `spatial-fill-reservations-check.py` passes on the real solver.
