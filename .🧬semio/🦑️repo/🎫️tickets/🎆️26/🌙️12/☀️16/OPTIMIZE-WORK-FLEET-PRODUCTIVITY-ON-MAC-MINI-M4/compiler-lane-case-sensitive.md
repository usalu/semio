# g1-m14 workspace stage: no born funded compiler lane (2026-12-19)

## Symptom
`ready-log-workspace-failed.txt` (03:06): `error: Case-sensitive host filesystem required for a directory partition`, thrown in `withRepositoryCompilerStoreOwnedV1` (`image-open` branch) by the nx task `@semio-tech/framework-rs:generate:prototype`. `repositoryRegisteredDarwinCompilerPlacementV1` returned nothing, so the plain `rust` partition (a mounted image) was opened and refused.

## Cause (evidence)
1. Birth authority never covers the workspace stage. `ensureDarwinCompilerLaneV1` only births when `requireDarwinRustBirthAuthorityV1` accepts the original command (`tools setup all`, `dependencies sync|ensure`, `cache gc`, the live MCP caller). The stage `workspace` is `run-many --projects=... --targets=build`: no authority, so `ensureDarwinCompilerLaneV1` returns silently and the compiler store opens the original partition.
2. Nothing else births it on a green worker. The only call site of `ensureDarwinCompilerLaneV1` is `withRepositoryCargoPreparationV1`; other compiler-store users (the nx command runner of `generate:*`, cargo provider, graph, native build) never called it. The stage `dependencies` is JS-only (`compiler-custody-dependencies.md`). The stage `tools` (`tools setup all`, which calls `provisionDarwinCompilerSubstrateV1`) last succeeded on m14 on 2026-12-16 and its inputs (tool table, `package.json`) do not include the birth code, so it stays green and never re-runs after the lane code landed.
3. m14 census (`partitions.json`, 03:05): `cache/compiler/darwin/parent` exists (17.2 GB fixed image), no child sibling directory: a parent was born, the funded child lane never was (or its dead birth directory was retired). `repositoryCommittedDarwinCompilerLaneV1` is therefore false and the lane is not adoptable.
4. Secondary hole: `ensureDarwinCompilerLaneV1` skipped the birth whenever the child directory merely existed with published custody rows (`repositoryFundedDarwinCompilerPresentV1`), although an interrupted birth directory is not adoptable; such a host would still have been refused.
5. Not caused by tonight's retirement changes: the retirement code (`birth/retire/dead-birth`, orphan child retirement in cleanup, `layout`) only removes unmounted, unleased, unfinished directories and never a committed lane; there is no sign on m14 of a live committed lane having existed.

## Fix
- `role-scope` schema `CompilerLaneDemand`: the build commands `run`, `run-many`, `test`, `cargo` (rows without `modes` admit every mode) are birth-authorized; `isCompilerLaneDemandV1` honours rows without `modes`.
- `compiler/🟦️.ts` `withRepositoryCompilerStoreOwnedV1`: when no lane is registered, call `ensureDarwinCompilerLaneV1(original,control)` and adopt again, so every compiler store consumer (not only cargo preparation) births the lane before the store opens.
- `birth/🛠️setup.ts` `ensureDarwinCompilerLaneV1`: skips only a lane that is committed and present; an interrupted birth is provisioned (and its leftover retired) instead of skipped.
- Refusal: both case refusals in the compiler store now first write a bilingual line (schema `LaneHint` in the substrate schema, `DARWIN_COMPILER_LANE_HINT_V1`) naming `repo tools setup all` / `repo dependencies sync --all`. The refusal message itself is unchanged, so the readiness `case-capability` classification stays exact.

## Tests
- `role-scope/tests/lane-demand.{json,test.ts}`: vectors for the build commands, SQLite oracle.
- `birth/tests/ensure.{json,test.ts}`: 32 vectors (platform x authorized x quoted x committed x present) against a SQLite oracle on the real `ensureDarwinCompilerLaneV1` source.
- Pre-existing failures in the touched folders (files changed concurrently by others, unrelated): `preflight imports and checks...`, `Darwin substrate binds case...`, `native dependencies checks before toolchain preparation`, `the compiler parent setup recovers...`, `strict compiler readiness...`, `retained compiler store keeps cut ancestry...`, `compiler store projects its admitted mode...`, `actual compiler opener proves directory case...` (the last reads `adopted` outside its port list).

## Not verified
No shell on m14 (mesh `shell` verb disabled): the actual birth on m14 and the stage retry (`workspace` retries in the background after the next code adoption) are to be observed in its next `ready-log-workspace.txt`.

## Follow-up: nested task process has no birth authority (g1-m14, generate:prototype)
The first fix was live but the lane was still unborn: the compiler store of `generate:prototype` opens inside the nx task process, whose caller authority is `native-owner-command` (no original `arguments`), so `requireDarwinRustBirthAuthorityV1` refuses there and the store-level birth is a no-op.

Fix: the orchestrating command births the lane once. In `build/command/runtime/🟦️.ts`, right after `ensureTaskDependenciesV1` and before any task spawns, a Darwin command whose arguments are a `CompilerLaneDemand` (`run`, `run-many`, `test`) calls `ensureDarwinCompilerLaneV1(invocation,phaseControl)` (it holds the `build-orchestration` authority; a present, committed lane or a case-sensitive host returns at once). Nested task processes keep refusing to birth (no `arguments` in their authority) and only adopt the lane through the store-level path, so births never run concurrently. The store-level call stays for the orchestrated-in-process consumers. Caveat: a pure JavaScript `run`/`run-many` on a case-insensitive Mac now births the lane too (once per host).

Tests: `birth/🧪️tests/orchestrator.{json,test.ts}` (single birth call, placement after task dependencies and before the remote-execution spawn branch, guards, nested authority needs `arguments`); `ensure.test.ts` (32 vectors incl. unauthorized nested role) and `lane-demand.test.ts` still pass: 4 tests pass in the runtime, role-scope and birth tests.
