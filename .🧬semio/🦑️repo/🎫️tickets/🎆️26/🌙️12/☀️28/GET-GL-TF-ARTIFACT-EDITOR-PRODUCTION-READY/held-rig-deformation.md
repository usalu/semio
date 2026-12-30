# Held rig deformation and exact picking

The render stage now reuses a mesh's prepared deformation when the pose, node, morph influence array and skin world transform stay the same. Camera-only redraws leave joint matrices, morph weights and bounds in place. The stage still follows replacement materials and shadow settings on every draw.

A skinned mesh can move independently while its joint pose stays at the same time. Its inverse bind transform and local deformed vertices then change. The stage now assigns a new per-mesh deformation revision for that movement, so the exact picking hierarchy is rebuilt from the current local vertices. Pausing an unchanged pose enables exact picking without rewriting the deformation.

Before the change, five camera-only draws recomputed the same bounds five times. The independent Three.js ray also still hit after moving the mesh, while the stale hierarchy returned no hit. Both regressions now pass. The same-time pause case confirms that the face hit returns with zero bounds recomputations. The transport, pose, stage and raycast suite passed 50 tests. The mounted timeline and viewport run passed 31.

The Chromium production-stage harness also passed again with a layered skin. It retained the expected 29-pixel edit shift, byte-identical context restoration, and zero WebGL errors during drawing and release.

The full packaged browser check and Pages staging are still waiting for local memory capacity or an eligible fleet runner.
