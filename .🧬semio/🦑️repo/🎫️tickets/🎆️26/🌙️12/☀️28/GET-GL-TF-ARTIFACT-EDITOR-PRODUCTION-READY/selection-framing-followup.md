# Selection and framing follow-up

No additional defect was established in this pass; no production source changed. The glTF Delete Selection command explicitly returns an empty selection. That source inspection does not prove undo or browser behavior.

The glTF viewport derives a fit revision from document identity and frame epoch, and sends opened bounds in the scene fit lane. The host fit key includes this revision, so reuse of node and mesh IDs between two documents is not alone evidence of a missed refit. The host distinguishes user camera movement by revision. This is source evidence, not a fresh WASM/browser test.

The selection-fit path asks for the drawn scene; posed rig roots and deformed bounds are projected into fit records before bounding. Morph geometries are structurally excluded from batch rendering even though weight-only nodes are not marked animated. Thus those facts alone do not prove a batching or stale-pose failure. Four existing Three.js focused suites passed via repo tools exec --light bun test: 11 tests, 50 assertions. They cover posed bounds, interaction IDs, rotations, flight timing and duplicate root identity; they do not prove selection after native undo or a full editor import.
