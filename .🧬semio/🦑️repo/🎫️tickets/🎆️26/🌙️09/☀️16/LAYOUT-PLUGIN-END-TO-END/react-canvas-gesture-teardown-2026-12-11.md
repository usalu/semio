# React Canvas Gesture Teardown

Unmounting or reattaching `WasmCanvas` with a tracked pointer previously removed its listeners without cancelling the session gesture. The Layout Canvas factory depends on dispatch, pointer-action availability, presence publication, shell scope and original port, so an effect replacement can retire a live session while the same window remains. A Page Drawing child could retain the draft without its cancelled release.

The canvas effect now invokes the old session cancellation while a pointer remains tracked, before removing listeners. The mounted ReactDOM test with the real Layout canvas session ended on an active pointer and proved the missing cancelled `canvasPointerUp`: red `20261210T235237764Z-53057-nr36vk`, green `20261210T235300956Z-53486-r5ybus`. The existing test also exercises active cancellation and pinch. Full actor execution and live browser/Hub acceptance were not run.
