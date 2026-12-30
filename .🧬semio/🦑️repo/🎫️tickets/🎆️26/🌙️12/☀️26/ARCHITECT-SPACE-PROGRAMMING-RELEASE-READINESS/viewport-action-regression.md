# Architect graph viewport action

The neutral viewport action fixture covers no arguments, a missing viewport, a malformed viewport, an explicit origin, and a moved camera. A new Rust regression in the separate window-ownership suite drives the real `ArchitectPlayApp::command_from_action`, expects errors for the first three, and compares decoded coordinates for the latter two; it also checks that the default graph configuration leaves the viewport unset. The existing graph scene test distinguishes that unset value from an explicit origin.

The ticket-local Ajv oracle independently checks the fixture and inspects the active Rust handler and graph scene wiring. Its focused Bun run passed 12 assertions (`20261228T135431263Z-88999-ul8g8e`). The Rust regression has not been compiled or run, and the oracle's source checks are not a substitute for executing it. No Rust build was started.

## Window ownership assertions

The live window ownership test compared optional saved viewport fields to a bare Viewport2d before and after reopening. Both assertions now compare to Some of the same coordinates; command input stays a required Viewport2d and the separate default-none test remains. No other viewport comparison mismatch was found in that test file. The existing independent viewport fixture passed 1 test and 12 assertions (20261228T145422625Z-39667-vc9njm). This is not a native compile or execution. The eleventh capture was not changed.
