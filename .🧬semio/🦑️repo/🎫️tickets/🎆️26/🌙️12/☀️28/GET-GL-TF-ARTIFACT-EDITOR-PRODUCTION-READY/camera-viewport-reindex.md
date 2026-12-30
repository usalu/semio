# Authored camera selection after scene edits

The glTF camera lane derives camera IDs from scene node positions. When nodes were inserted or deleted, looking through a file camera could switch to a different camera that inherited the previous position.

The mounted viewport now reconciles the selected camera when the node count or camera IDs change. It follows an exact match of the camera's name, projection and ancestor transforms when the match is unique in both scene versions. A missing or ambiguous match restores the user's free-view camera and navigation controls. Simultaneous changes to a camera's name, projection or transform can make a reindexed camera ambiguous and return to free view.

All five mounted regressions failed before the change. They now pass for insertion, deletion, deletion of the viewed camera, identical cameras, and equal local transforms under different parents. They verify the actual camera picker, viewport camera matrix and navigation controls. A separate Three.js camera and node hierarchy supplies the expected transform and projection. The mounted timeline and viewport run passed 26 tests. The adjacent playback, pose and stage run passed 41.

## Release state

The browser descriptors, guarded staging, both local native tests and fleet observer remain active. The current native capacity sample remains in a danger state with negative memory headroom. The fleet store briefly could not be read, then recovered. The one host marked free lacks current setup readiness and its replica reports a deliberate sync pause. The automatic observer still finds no eligible runner. The Pages checkout holds only its setup files, and no candidate or verified release digest exists.
