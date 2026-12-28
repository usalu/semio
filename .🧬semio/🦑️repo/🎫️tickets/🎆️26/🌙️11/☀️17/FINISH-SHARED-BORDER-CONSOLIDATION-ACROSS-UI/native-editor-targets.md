# Native editor control ownership

## What changed

The native shell now resolves a mounted window and the app that owns it before accepting a utility. The same check applies to direct activation, guest responses and agent assignments. A guest response must match the controller and the originating plugin instance when supplied. Tool effects without enough information to distinguish two live controller owners are ignored. Agent tool assignments and observations follow the focused app. Title and icon overrides use the addressed window's owner.

Native action forms and bridge requests use the same pane action resolver. A staged argument must be declared on the addressed action. Native command controls and the bridge share a full-address lookup against the active palette. Viewer palettes omit mutations. A stale execute event leaves the open command and staged data alone.

Both renderers now use the same named arguments for appearance, driver, locale, terminology and theme. The shared shell executor fixture uses the existing owner-qualified key `os:os.setLocale`. The bridge test uses the real browser OS registry. Its previous hand-written command list failed seven new positive cases.

## Verification

- [Renderer selection](vitest-editor-targets.config.ts) passed 877 tests in 43 files, including 39 bridge cases. Duplicate Three.js warnings and a synthetic missing-program diagnostic remain. [TypeScript](native-editor-targets-types.cjs) reported no errors in the changed browser test.
- [Tree-sitter checks](native-editor-targets.cjs) parsed ten edited Rust sources. They extracted the five setting declarations from the command vector and compared their argument names against the six shared positive and negative argument cases.
- Added Rust cases for stale commands, nonexistent windows, incorrect argument ownership, spawned tool focus and misaddressed effects. Updated the vector staging test to declare its action. The checks above do not run the Rust tests.
- The [geometry harness](panel-edges.py) waited over ten minutes for a 3,584 MB Cargo reservation. The scheduler still reported a 4,670 MB shortfall after 598 seconds. I cancelled that queued compiler request and confirmed its process ended and the generated directory was removed. Native compilation, execution and geometry remain unverified.

## Scope

This pass covers shared browser fixtures and the native shell's input and reply paths. End-to-end plugin sessions, native platform runs, the full visual audit and remaining monorepo inconsistencies still need verification. See [browser ownership](editor-targets.md), [native shortcuts](native-run-scope.md) and [shared borders](panel-edges.md).
