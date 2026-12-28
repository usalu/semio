# Editor input and document ownership

The OS renderer now scopes tools and commands to a running app instance and utilities and actions to a window of that instance. Two running copies of one editor can have different tools. Two windows with the same guest name can have different utilities. This pass covers shared renderer behavior. See [pane geometry](editor-pane-geometry.md) and [shared borders](panel-edges.md) for the corresponding layout work and its limits.

## Decisions and evidence

- Puzzle brush definitions include nonmutating utility runs without preferred preview windows. Remembering an app-wide window for such a run could send the second brush to the first pane. Utilities now require their own live instance and declared kind. App tools can reuse a remembered target while its kind still qualifies.
- For a run shortcut I chose an explicit binding first, then the addressed pane’s active runnable utility, then the app’s armed runnable tool, then the only runnable tool in the current mode. An unowned utility cannot displace the app tool. A regression case first produced fill instead of brush.
- A background mode change left brush armed after the editor switched into a mode that excluded it. The mode handler now checks the addressed program’s register, even while another editor has focus. A queued primary mode update checks the captured app and instance before applying.
- Refreshes, context menus and effect continuations now use the addressed program’s inputs. Continuations preserve declared command identity across missing ports. The same blur rule applies to primary and spawned editing gestures.
- Command forms read the active document. Action panes read their own document, including a background pane. The renderer type check exposed a disconnected source resolver and a duplicate documents field. Both were corrected. The retirement error also stores retryability using syntax supported by the renderer.
- The expanded suite exposed stale test setups. Tests now mount command panels inside a shell scope in English and German, provide the session work ledger and exercise dispatch and window ownership directly.

## Verification

- [Vitest selection](vitest-editor-rosters.config.ts) passed 767 tests in 41 files. JSON cases exercise utility runs and shortcuts, refresh, gestures, form ownership and continuations. Lodash independently checks fixture choices. The suites include React rendering, command dispatch, lifecycle and shortcut tests. Duplicate Three.js module warnings remain.
- Bun passed the separate command focus test with 14 assertions, including SQLite checks.
- [Selected TypeScript check](editor-roster-types.cjs) reported zero errors for 29 sources. The final [renderer check](areas-types.cjs) with the renderer option reported zero errors for 1,160 sources.

## Open coverage

These checks exercise the shared TypeScript renderer and selected integrations. They do not establish parity for every plugin, native shell, theme or device. Earlier native geometry compilation timed out under scheduler capacity constraints. This pass did not establish native execution or run the platform matrix on Windows, Linux and devcontainers. The broader monorepo goal remains open.
