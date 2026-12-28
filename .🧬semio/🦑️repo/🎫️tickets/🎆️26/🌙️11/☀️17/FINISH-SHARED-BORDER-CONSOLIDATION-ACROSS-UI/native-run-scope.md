# Native editor shortcuts and utility selection

The native shell resolved a run shortcut as an ordinary window action. A required tool argument could open a form before the shell consulted the current pane’s runnable utility or the app’s armed tool. The native action handler also toggled a utility off on an explicit repeat selection.

## Rules and changes

- The native shortcut path now resolves the binding, then an active runnable utility declared by that pane’s kind, then the active runnable tool of the current app mode, then its sole runnable tool. This priority follows [the renderer ownership decision](editor-rosters.md). With no unique choice the existing form path remains available.
- The resolved run keeps other arguments, addresses the selected window and uses the captured app owner. The shared nine-case JSON table covers inactive, ambiguous and foreign cases. The native law tests the selector. It does not drive a full editor shortcut through a plugin.
- Explicit selection preserves the utility on repeat. An empty identifier clears it and a normal second press toggles it off. The native test now dispatches the action against the split-pane shell before the missing plugin stops forwarding. The web test reads the same steps in English and German and compares the reducer with an independent Lodash projection. Both locale tests failed before the harness passed the selection flag.

## Verification and limits

- [Renderer suites](vitest-editor-rosters.config.ts) passed 771 tests across 41 files on the final run. Duplicate Three.js module warnings remain. [TypeScript](native-run-types.cjs) reported no errors in either edited test.
- [Tree-sitter](native-run-parse.cjs) parsed the six edited Rust sources. This confirms syntax only.
- Cargo test run_chords_use_the_addressed_pane_then_the_armed_mode_tool in semio-renderer-wgpu-shell-tests-chrome-3 timed out at the repository MCP boundary after 300 seconds. A follow-up check showed no matching active scheduler job or outstanding capacity request. Native compilation and execution remain unverified.
- I cancelled the [geometry harness](panel-edges.py) after more than seven minutes waiting for a 3,584 MB reservation. No generated folder remains. Native geometry, end-to-end plugin execution, cross-platform runs and the wider monorepo audit remain open.
