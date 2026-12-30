# Rigid node and light updates in a held pose

The renderer keeps a rigid node's already-applied transform when it still matches the held pose. A host replacement of the local matrix is detected and corrected, and a new playhead pose updates the node normally. Authored lights are positioned whenever the rig pose changes. Camera-only redraws reuse their current positions and directions.

The neutral fixture reproduced five redundant rigid world-matrix updates over five held-pose redraws. The same fixture now verifies zero rigid or light updates across those draws, one node update to restore a replaced matrix, and the expected transform and spotlight direction changes after scrubbing. The fixture runs against the production stage in a real Three.js scene assembled with the independent GLTFLoader. The transport, pose, stage and raycast suite passed 52 tests. The mounted timeline and viewport run passed 31.

The Chromium production-stage harness passed again with a layered skin. It retained byte-identical context restoration, the expected 29-pixel edit shift, and zero GL errors. It measured zero bone texture uploads during camera and mesh-transform redraws and one after a joint edit.

The release descriptor, guarded staging, both local native tests and fleet observer were polled live. Local memory pressure and the lack of an eligible fleet runner still gate the packaged browser check and Pages staging.
