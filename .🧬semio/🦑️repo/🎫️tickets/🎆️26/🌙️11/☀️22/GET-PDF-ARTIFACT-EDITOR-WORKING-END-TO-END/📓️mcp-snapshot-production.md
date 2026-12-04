# MCP Snapshot Production

The MCP native release producer now accepts the optional fifth argument `{ snapshotSources: true }`. It requires original release authority, preserves an inherited managed snapshot when present, and otherwise prepares and captures a checkout under the existing bounded retry. Compilation uses the snapshot while live source origin remains subject to the existing completed compiler observation and publication recheck. Existing callers retain live-source behavior.

Cargo source records previously retained snapshot dep-info paths, which could misrepresent later live-source freshness. The writer now maps a snapshot source only when the issued compiler closure proves it as a file, leaves foreign paths alone, and refuses an unproved snapshot path. The current live-equivalence check still gates publication. The real Cargo dep-info roster has not been exercised; a snapshot dependency missing from the issued closure fails closed.

The neutral source-origin fixture and independent SQLite check passed (1 test); the MCP staging suite passed (36 tests, 452 assertions). A red focused test preceded each implementation. No Cargo or release was started.

## Snapshot-keyed publication reader

The managed reader accepts an explicit source root while retaining the original workspace compiler store and exact manifest-derived storage key. It checks the managed snapshot receipt and process hold, verifies physical manifest containment, and derives the marker owner relative to that root. The admitted reader forwards the same option. Its marker proves owner and inventory but does not bind the executable to a compiler observation or snapshot receipt: callers must retain and compare actual captured executable digest, size, and permissions. The snapshot receipt verifies the rows digest and root identity, not current source bytes.

The neutral owner vectors and SQLite oracle plus the reader authority-order test passed (2 tests, 16 assertions); module import passed. No Cargo or actual snapshot-keyed publication was run. A producer with `liveSourceOrigin` instead uses the live manifest key and still requires live equivalence.

## Explicit snapshot Hub

The managed Hub host accepts `snapshotSourceRoot` only for an original release invocation and excludes canonical-live snapshot and development-state options. It validates and holds the managed root, builds from the source snapshot without live equivalence, then opens the snapshot-keyed publication and compares digest, bytes, and permissions with the actual completed Cargo capture before creating the private Host.

The neutral fixture and SQLite oracle passed four agreement and mismatch vectors, plus incompatible option and non-release refusals (one test, 60 assertions). The execution module imported. The existing broader Host suite did not initialize because `🌎️hub/🧪️tests/🔐️cad-root-ingress/🧾️completion.ts` could not find `schema.definitions.Protocol.const`. No Cargo ran and the new path has not been exercised with a real compilation.

## Native MCP release memory

R24 showed the plugin runtime library at release optimization 3, linker-plugin thin LTO, and one codegen unit; its broker forecast reached 11,339 MiB against a 10,240 MiB local maximum. The native release profile now assigns this package eight codegen units on the root repository workspace, preserving optimization and thin LTO. Neutral platform/role vectors and independent TOML validation passed (two tests, 75 assertions); the new recipe has not been compiled or measured.

The offload peak key includes codegen configuration, but the live compiler broker unit-history key omits it and prefers old global unit observations. It can therefore reject the new recipe using the prior forecast before measuring it. The broker request has no codegen field: a principled correction needs coordinated schema, Rust scheduler and TypeScript probe changes, plus history identity and sibling-forecast handling. The active frozen broker cannot adopt such a change. No measured evidence or guard was removed.

The scheduler admission and cached-request schemas now carry an optional positive `codegenUnits` count. The Rust scheduler extracts the last split or joined compiler flag from expanded arguments; absent flags omit the field, while malformed or zero declarations send an invalid sentinel so the schema refuses admission. A neutral TSV supplies the same Rust parser vectors, including repeated flags and invalid declarations. The Bun/Ajv schema test passed (26 assertions); the Rust scheduler test awaits the coordinated compiler lane.
