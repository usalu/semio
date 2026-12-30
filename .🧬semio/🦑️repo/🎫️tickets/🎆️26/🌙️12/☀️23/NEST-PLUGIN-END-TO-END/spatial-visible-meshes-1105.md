# Spatial viewport meshes and fault markers

The 3D viewport computes bounds and checks mesh buffers for part kinds only when it projects a visible copy. Visible copies of the same kind share that work. Load playback filters placements before projection and does not create waiting bodies. It keeps bin coordinates from the full layout, so the view stays stable as a copy enters the playback sequence.

The viewport sends one mesh for each drawn part kind and always sends the unit mesh used by cages, obstacles, and pin edges. Selected waiting copies still contribute their mesh when they appear beyond the current page. The full mesh export remains available. The browser residency path keys unchanged records by mesh wire text. Nest viewport instances reference mesh IDs and this producer does not emit index-based trace instances. See [World3d contract audit](world3d-mesh-residency-audit-1101.md).

Committed linked geometry now participates in the same canvas fault audit as inline geometry, using the immutable child capture. If the necessary child contents are unavailable, the audit does not infer a violation. Live solver previews continue to use revision-fenced faults from the solver.

## Verified

- An extracted Rust check exercised real projection functions against stand-in geometry. It passed waiting-page changes, off-page selected copies, playback, and one geometry validation per visible kind.
- The actual browser residency module passed the same language-neutral page and playback sequence. It reused unchanged mesh records and rebuilt a changed linked mesh. This ran in Bun and did not mount the canvas or exercise GPU picking.
- Rust parsed both updated scene files, the JSON fixture parsed, and the scoped whitespace check passed. The native viewport fixture tests cover mesh references through page changes and playback and a committed linked outside-target fault marker. Those native tests have not run.

## Build and staging

The Pages checkout was clean. Repo capacity measured 6,323,646,464 free bytes, below the 8 GiB compiler floor, and fleet status reported no registered execution workers and HTTP 401 from the scheduler. No current-source browser release entered staging.
