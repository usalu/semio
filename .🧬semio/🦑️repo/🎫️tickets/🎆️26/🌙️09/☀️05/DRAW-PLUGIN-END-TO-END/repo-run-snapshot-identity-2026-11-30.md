# repo run / repo cargo inside the source snapshot (2026-11-30)

## Findings
- "Canonical build task identity required" is thrown only in `buildInvocationGraphSelectionV1` (`🏗️build/🕸️graph/🚪️admission/🟦️.ts`) when a `run`/`inputs` argument list has no `project:target` at args[1].
- `unknown command "cargo"; usage: repo ./📜️script.ts <repo|build|test>` comes from `ScriptRouter.run` (`🧭️routing/🟦️.ts`). The router built in `runAdmittedBuildCliV1` registers `repo|build|test` and dispatches on argv[0].
- The `repo` launcher always execs `door/📜️script.ts repo <args>` (launcher entry-contract test). So argv[0] is `repo`.
- Root cause (confirmed for cargo): `snapshotDoorV1` passed `typed.slice(1)` when typed[0]==="repo" as the child's arguments. The child re-enters the same door without the `repo` word, so the router sees `cargo` (or `run`, `test-file`) as its command. Every root-mode re-exec (cargo, test-file, typecheck, test) was broken.
- `run`/`run-many` are digest mode (in-process, no re-exec), so this strip does not by itself explain the identity error for `repo run`. The same error was already seen on 2026-11-22 for `repo run ...:test --dry-run` (GIS-PLUGIN-END-TO-END/ts-lane-results.md) without snapshot mode on, so it is likely a separate or transient defect (concurrent edits of the build tooling); not reproduced (a dry run only read the graph for 300 s and was cancelled).

## Fix
- `📸️snapshot/🚪️door/🟦️.ts`: new `snapshotDoorRequestV1` builds the `snapshotRunV1` request and hands the typed command line to the child unchanged (leading `repo` kept).
- Test: `📸️snapshot/🧪️tests/🟦️.ts` (door request keeps `repo run ...` and `repo cargo ...` as typed). `repo tools exec --light bun -- test ./📸️snapshot/🧪️tests/🟦️.ts`: 19 pass, 0 fail.

## Changed files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`)
- `📸️snapshot/🚪️door/🟦️.ts`
- `📸️snapshot/🧪️tests/🟦️.ts`
