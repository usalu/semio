# 3D playground cancellation timeout

The full React suite recorded a timeout of 209.8 seconds against the cancellation test’s 180-second limit; the log does not identify which awaited step stalled. The same test passed in isolation (1.60 seconds in the test, 4.32 seconds overall). The entire playground-tabs file also passed (26 tests, 11.15 seconds overall). Both runs used one worker and the project’s React Vitest configuration.

The test executes the real model preparation and software viewer. The evidence does not establish a deterministic product defect or a test-only fix, and increasing a timeout would conceal the failure. No runtime or test files were changed. Re-run the complete suite under comparable build load if the timeout recurs and capture the pending stage before changing behavior.
