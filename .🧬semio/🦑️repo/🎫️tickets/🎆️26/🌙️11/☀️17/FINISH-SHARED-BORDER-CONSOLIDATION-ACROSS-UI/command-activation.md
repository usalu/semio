# Command and tool ownership across editor switches

## Reproduced behavior

A retained form and a tool measure from one editor remained callable after another instance of the same app became active. Both callbacks submitted work. The old form also reset a command draft and emitted a tutorial event. The problem reproduced again when focus returned to the original document.

## Changes

The command bar now receives the focused program directly from its scope. The React activation check covers command invocation, staging, resetting, tool controls and late direct-command completion. It checks the program identity and, for mode commands and tool measures, the active mode. A plain change of window within an app preserves its commands and tools. Changing modes preserves app commands. A previous activation stays expired when the user returns to the same document. Unknown commands are skipped before submission or tutorial recording.

Command field identity now includes the focused program. Shell commands retain shared form identity. I removed the obsolete routing predicate and replaced its source-text assertion with calls to the actual handler for examples, mutations, clipboard operations and view commands. The world surface fixture now includes the component selection IDs already published by the renderer.

## Verification

A language-neutral activation trace drives the real React command hook, command form and tool measure callbacks. The renderer's long configuration originally selected two files for the focused run. After registering the three missing form suites it selected five files and passed 119 tests. The broader editor selection passed 900 tests in 44 files. The runs overlap. The independent SQLite-backed receipt test passed all 44 assertions for owner and sequence handling. Simulated dropped effects were logged in the broad run.

The selected TypeScript check covered 1,244 sources and still reports the two missing generated table properties, rowHeaders and header. See [the grid report](grid-viewport.md) for generation and verification details.

## Outstanding verification

The hook tests exercise retained callbacks with controlled program sessions. They do not prove behavior for all plugins in a running native shell. Native builds, cross-platform visual checks and the remaining monorepo audit are still open.
