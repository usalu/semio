# Touch tap history after interruption

WasmCanvas kept the previous touch tap when an intervening touch was cancelled or a two-finger pinch began. A later nearby tap within the double-tap window could therefore dispatch a double-click even though the two taps were not consecutive. This can trigger the Draw double-click action unexpectedly. The mounted neutral cases reproduced both errors while an ordinary two-tap positive control passed (red run 20261230T023802320Z-317-8tvclc).

The renderer clears the candidate tap when a tracked gesture is interrupted, a pinch begins, a duplicate active pointer is cancelled, or the window aborts input. An unrelated hover exit does not clear it. The fixture is schema validated and SQLite independently returns the expected double-click count. The renderer gesture-abort and pointer-identity mounted suites passed 11 tests (20261230T023827763Z-16047-xirspq).

These are mounted simulated pointer events, not actual touch hardware or a full Draw browser run. No browser, heavy build, library or store code was touched.
