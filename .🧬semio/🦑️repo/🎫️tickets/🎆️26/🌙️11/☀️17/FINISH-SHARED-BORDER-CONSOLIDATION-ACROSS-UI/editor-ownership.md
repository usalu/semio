# Editor ownership and terrain controls

## Manifest inspection

A source scan grouped Rust editor files under the s plugin artifact tree by plugin and artifact. It examined 100 groups for utility registrations and potential window references. The 15 groups with registrations and no apparent local references were Norm variants. Their shared viewport definition registers the transform utility. Lowpoly and Remodel use explicit per-window utility lists. This was a structural scan, not a fully resolved registry comparison. No generated composition descriptor was available at the local development package path.

## Dispatch

- Browser diagnostic and action enumeration now share a check for app roster interaction verbs. An addressed window without selection no longer accepts a shared selection verb. An unknown target cannot inherit a shared action. The existing generic app roster and catalogue queries remain.
- Native staged actions resolve the actual kind of the pane and stamp the originating instance on dispatch. Native invocation checks declared actions against the addressed kind. Commands share surface projection without becoming window-owned. Explicitly addressed actions project the target instance's view and utility. Framework and undeclared native verbs still rely on the other dispatch gates.
- Keyboard tools and commands now use the focused program's active mode and plugin. Commands capture their address before deferred input and clipboard work. The shell's initial mode follows the app's declared default.

## Terrain measurement

The panel now follows its window chrome edges with a shared frame, a contained vertical scroll region, adjoining measurement cells and wrapping coordinate inputs. The coordinates and profile alternatives remain foldable. Invalid inputs are associated with their feedback. Escape uses the event's window or, without an origin window, the active window. Standalone panels retain direct Escape handling.

## Verification

- The retained editor-check.cjs harness passed the selection and dispatch vectors, tool isolation tests, focused command owner cases and the extracted hosted keyboard callback. Ajv checked expected owners. Browser and native tests share the procedural dispatch matrix.
- The retained terrain-check.cjs harness used React, JSDOM and Testing Library on the terrain panel, model and shared row implementation. It passed coordinate validation, decimal comma entry, eight covered measurement rows, eleven profile samples, initial fold state and both two-window Escape cases. The border painter and unrelated surface services were isolated. It does not verify physical pixels.
- TypeScript syntax and relative imports passed for nine modules. The retained editor-rust.cjs harness parsed nine Rust files with the installed Tree-sitter Rust grammar without syntax errors. Parsing does not establish type or build correctness.
- The fleet accepted the procedural and native pane test request on g1-m11. The run 20261227T034357809Z-37032-wtntv7 ended with exit code 2 after 360 seconds during checkout synchronization. Neither suite ran. The later shortcut and terrain edits were outside that submitted snapshot.

## Remaining verification

Run full browser and Rust suites, verify live host focus changes with simultaneous editors, and inspect complete screens for painted borders, overflow, focus rings and touch targets. Review remaining editor-specific layouts and manifests, including utilities created by shared builders. Whole-repository consistency is still unverified.
