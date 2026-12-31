# Viewport surface regression checks

The initial 63-file viewport run passed 270 cases and surfaced seven failures. Three came from the working-plane fixture pointing to ray-distance vectors, the pick test reading an obsolete point field, and the normal-adjacency test loading a fixture without indexed normals. The updated tests preserve the current hit contract, including rejecting a hit at the ray origin and keeping disabled and provisional objects out of the working plane.

The four-file focused run passed 23 tests in run `20261230T155059879Z-63407-9k28ze`. Three.js independently validated transformed and clipped ray hits, normal recomputation after repeated edits, and containment by conservative bounds. Fixtures cover the nearest visible mesh, disabled and provisional entries, clipped meshes, connected triangles affected by a vertex move, and disconnected authored normals.

The remaining initial failures were two missing image-preview APIs in old tests and two WebGL pixel checks whose test browser was missing from the default cache. An image publication fix and targeted checks are in progress. The pixel tests were restarted against the repo-managed Playwright cache.

The pinned Chromium browser rendered both WebGL pixel cases in run `20261230T155117392Z-67296-wi8xim`. The assertions verified visible section-cap colors and blended GLB opacity while preserving ray picking. The current scene image registry and picture checks passed ten focused tests. See [scene image previews](webgl-scene-image-preview.md).
