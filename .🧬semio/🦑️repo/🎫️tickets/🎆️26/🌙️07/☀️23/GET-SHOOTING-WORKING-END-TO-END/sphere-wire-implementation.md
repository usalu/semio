# Sphere wire implementation

`unit-sphere.json` independently transcribes the `SolidPrimitive::Sphere` recipe: vertices `(0,0,-1)` and `(0,0,1)`; a circle meridian with frame `(x,z,-y)` over `[-π/2,π/2]`; constant pole lines over `[0,2π]`; and four trims in the native order south, seam, north, seam. Labels are exchange identities, not native arena indices.

The schema admits the explicit `kind: collapsed` edge field. The reader confines it to the full native sphere loop and validates both poles, pole curves, seam curve, trims, opposite seam uses, and pole incidence. Ordinary zero direction lines and non-manifold uses are rejected. Admission remains topology-only (`geometryCertified: false`).

The lightweight repo tool invocation of `topology-test.cjs` passed: AJV validated the fixture and schema-valid mutations; the reader accepted sphere, cube, cylinder, cone, and torus, and rejected the singularity and topology mutations. `repo test-file` could not start because of the host capacity queue, so the same test file was executed through `repo tools exec --light node`. Rust and browser integration remain with their respective owners.
