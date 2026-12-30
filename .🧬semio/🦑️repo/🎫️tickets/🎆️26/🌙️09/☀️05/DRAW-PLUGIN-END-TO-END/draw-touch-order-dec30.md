# Draw touch command ordering

The Draw touch bar sent draft Back and Done directly and concurrently, unlike the keyboard command lane. A mounted test using the real shell hook and toolbar held Back open and reproduced Done reaching dispatch before Back completed.

Touch Back and Done now use the same ordered lane as their keyboard equivalents. Canvas Escape retains its existing interrupt path. The neutral fixture checks Back-before-Done and Cancel interrupting a pending Back; SQLite independently specifies the resulting call order. The test verifies dispatch ordering and does not claim a live browser/device undo-history proof.

Validation: the configured gesture-bar, Canvas2d gesture-bar and mounted ordering suites passed 22/22. The new test is in the renderer Vitest include list.
