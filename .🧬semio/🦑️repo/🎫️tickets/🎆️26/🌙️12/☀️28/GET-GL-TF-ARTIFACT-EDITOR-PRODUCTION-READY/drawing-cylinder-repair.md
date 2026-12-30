# Drawing cylinder section repair

The missing analyticSectionBodies export was restored in the shared worktree while this audit was in progress. It associates section bodies with one recognized source mesh, rejects mixed or deformed ownership, and replaces a corroborating cylinder or cone section with an analytic cap. The contour comparison now yields during the inner scan, reuses geometry objects, and declines unusually large coarse loops.

Added regressions for a source with multiple bodies, an open contour, and an unrelated displaced contour. The language-neutral cylinder cases and schema use Three.js CylinderGeometry and Plane as independent oracles. The focused run passed 11 cylinder and 3 cone tests. The previously blocked rig stage suite imported successfully and passed all 15 tests.

The repo test-file call was queued behind host capacity; focused validation ran through repo tools exec --light bun -- test with explicit relative test paths.
