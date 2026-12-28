# Viewer solid framing

The read-only viewer framed imported meshes but sent replayed solid meshes through the fixed camera without a fit request. A box centered at [100, 200, 300] therefore opens far outside the default origin view. The renderer now derives bounds from the actual replayed mesh and requests the same fit already used for imported stock. Empty meshes retain the previous empty view.

The neutral fixture `solid-frame.json` describes a 2 × 4 × 6 box and its world-space bounds. The viewer regression creates this stock and asserts the resulting surface fit. Before the change the solid branch always returned no bounds and the test's required fit was absent. The independent Three.js Box3 check agrees with the fixture; `repo tools exec --light node -- .../viewer-solid-frame-oracle.mjs` passed (run 20261228T021726061Z-2593-d61ff3).

The scoped Rust test was submitted through `repo test-file` but remained queued with no execution output for over three minutes and was cancelled. Blocker g1-m03-538 records the runner/capacity issue. No compiled Rust or browser acceptance is claimed. The fresh release and native artifacts remain separately blocked as recorded in the release acceptance report.

## Renderer fit and fixture audit

The current World3dHost mounts WorldAutoFit only for an enabled fit. Its fit key includes revision, camera seed and published bounds. The Viewer publishes revision 0; a changed bound may re-arm fitting before user navigation, but the renderer records navigation against that revision and world3dAutoFitOwed then refuses a fit, including when bounds change. The fit memory records a completed whole fit so the same key is not repeatedly applied. This is source-level evidence, not a mounted orbit test.

The no-mesh branch returns empty arrays and no bounds before the fit scene is built; an empty position buffer also produces no bounds. The existing MeshWindowKit path remains in use for both. The replay kernel centers box primitives by subtracting half each dimension before applying the snapshot pose, matching the fixture's center and bounds. The test still awaits compiled execution. No new production edit or build was made in this audit.
