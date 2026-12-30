# World3d component preview

The renderer already imported a component preview module that was absent from the shared tree. The restored module binds authored vertex IDs to draw buffers and gives the active instance temporary geometry. It updates authored mesh samples, repeated triangle corners, line endpoints and marked wide lines together.

The preview converts world translation into geometry coordinates and uses the widget pivot for instance-local rotation and scale, matching Lowpoly’s committed transform. An odd number of negative instance scales reverses the local turn. Preview updates always start from the original sample positions. Closing releases the temporary buffers, restores the originals when they are still active, and preserves any replacement published by the renderer.

The language-neutral fixture covers a translated, rotated, nonuniformly scaled instance and a mirrored case. Direct Node execution of the TypeScript module using the Three.js renderer classes agreed with all four independent fixture results. The witness also checked repeated updates, shared geometry, wide lines, cloned geometry disposal, and a geometry replacement during the preview. The repository test waited for host capacity and was cancelled to leave capacity for the release build.
