# Enclosed overlapping cavities

The placed renderer requires the union of two overlapping enclosed spheres and a third disjoint sphere. The composition uses the existing enclosed union and appends the third sphere with exact Float32 stock-face certification and disjointness checks. The result exposes only `unionRim`, preserves the three cutter surfaces in input order, and spends separate reserved portions of the supplied check budget. A stock angular limit of π/16 keeps the independent exact face-versus-vertex check within the default budget for the neutral fixture; the supplied angular limit remains an upper bound.

The language-neutral fixture and focused Three.js checks cover orientation, sphere radius, triangle limits, cancellation, intersecting third cutters, and exhausted budgets. The combined focused and existing sphere-union suites passed 10 tests and 737,453 assertions with `repo tools exec --light bun -- test`.
