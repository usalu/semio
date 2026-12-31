# Cylinder section API

The analytic dispatcher and cylinder fixtures expect `sectionCylinder`, while the cylinder module exposed the older `cylindricalCap` contract. The module now implements the current contract directly, including finite cylinders, clipped conics, axial cuts, affine validation, and screen-bounded sampling. Existing schema-backed cylinder fixtures use Three.js for independent mesh-plane intersection validation.

Repository `test-file` and `typecheck` were started; both remained pending while the local sealed project graph was unavailable and were cancelled without a result.

Sphere and cone section exports were aligned with the analytic dispatcher. Sphere geometry uses the certified center and radius, and the dispatcher corroborates its sampled contour. The cylinder, sphere, and torus suites passed together (24 tests); a further sphere ownership and mismatch regression passed in the cylinder suite (14 tests total). Runs used `repo tools exec --light bun -- test`.
