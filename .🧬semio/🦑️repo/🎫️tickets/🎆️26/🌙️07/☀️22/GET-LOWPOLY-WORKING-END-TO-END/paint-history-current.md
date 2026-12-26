# 3D paint history

The immediate undo journey against the pre-fix site at localhost:6094 failed twice after the changed texture was visible (981 ms on the repeat), timing out at 60 seconds. A diagnostic-only five-second delay after the stroke passed: undo 311 ms, redo 166 ms. The delay was removed from the journey. This isolates an ordering race: the World3d host queues the release behind in-flight paint samples while the shell may dispatch undo independently.

The World3d paint lane now registers each released stroke as an edit turn with the existing input barrier until that stroke's queued commit settles, using the existing 30-second routing timeout rather than the ordinary three-second edit timeout. Active strokes, cancellation and pointer input remain outside this added hold. Each release has its own completion, so a later stroke does not extend an earlier stroke's hold. The original immediate-undo browser journey remains intact.

Verification: the existing Bun paint gesture suite passes all 8 tests, including queued release ordering, active-gesture blur cancellation and the longer timeout without holding viewport input; 55 assertions. The mounted model-view stroke test now asserts undo and redo against the original and painted pixels. Its repo test-file request was cancelled during admission at the coordinator's request; it has not run. The updated renderer has not yet been built and the immediate-undo browser journey has not yet been rerun against it.

The repo test-file route for the small TypeScript suite refused a 768 MB preparation grant with the governor disabled; normal admission was cancelled to leave memory for the release build. The bounded suite passed through repo's Bun tool route.

The shell action wrapper sends a paint action first, registers its returned outcome with the barrier, and returns it without waiting for the barrier; the paint lane therefore does not await its own hold.

Changed files: `🚦️input-order/🟦️.ts`, `World3dHost/🖌️paint-lane/🟦️.ts`, `World3dHost/🔀️paint-and-projection/🟦️.ts`, `World3dHost/🧪️tests/🖌️paint-gesture/🟦️.test.ts`, and lowpoly editor `🧪️tests/🔌️mounted/sequences.rs`.

## Immediate undo and redo against the rebuilt renderer

On localhost:6097 the previous journey reached undo but timed out on redo because it compared PNG bytes sampled from a transient stroke preview with a committed texture encoded by a different PNG encoder. That preview may also omit queued pointer samples. The journey now records the last published mesh texture before undo restores the initial texture, decodes PNGs to RGBA, and compares pixel hashes and dimensions. It still sends undo immediately after the first visible stroke change, then checks that undo restores the initial pixels, redo restores the final pre-undo pixels, and geometry and instances remain unchanged.

The updated journey passed against 6097: stroke 1,149 ms, undo 6,352 ms, redo 6,821 ms. The latter timings include the journey's pixel decoding and transfer, so they are not pure input latency measurements. One first diagnostic failed before painting because the scratch page lacks Web Crypto; hashing was moved to the Bun process, and the reported run passed.

Additional changed file: ticket `journeys/features.ts`. The mounted native regression remains unrun.
