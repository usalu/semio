# test-file on CAD editor suite roots

## Root cause
`repo test-file` runs inside a source snapshot. The snapshot policy (`📸️snapshot/🔣️.json`, `rustRoots: ["✏️s"]`) and the land policy (`heavyMembers: ["node_modules","🔌️plugins"]`) do not copy `✏️s/🔌️plugins`; the snapshot holds a symlink to the live tree. `resolveTestFilesV1` (`🔬️test-file/🟦️.ts`) took `realpath` of the file and required it inside the snapshot root, so every file under the plugins resolved to the live checkout and was refused with `file.outside` ("File is outside the checkout"). It was not emoji normalization and not Rust routing.

## Fix
- `🔬️test-file/🟦️.ts`: `resolveTestFilesV1(root,directory,files,rules,live?)` also accepts a real path inside the live checkout root; the posix path is relative to whichever root matched.
- `🔬️test-file/⌨️command/🟦️.ts`: passes the live root from `environment[snapshotPolicy.environment.liveRoot]` (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`).
- Regression test added in `🔬️test-file/🧪️tests/🟦️.ts` ("on a source snapshot a heavy member linked from the live checkout resolves..."): without the live root the linked file is refused, with it accepted, and a file outside both roots is still refused.

## Routing
Already present: the dry run now routes the Rust `[[test]]` root to `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-cad-cad-editor --test cad_editor_import_media` (mode cargo, runner cargo-test, budget 900 s). No routing change was needed.

## Verified
- `repo test-file --dry-run --lang=en -- <import-media root>`: passes, prints the route above.

## Verified (update)
- Unit suite of test-file (incl. the new regression test) via `admit.sh 1536 2 repo test-file`: passed, 34 pass / 0 fail, ran on fleet machine g1-m14 (log `🗑️generated/testfile-unit.log`). This also shows ordinary TS test-file runs offload to the fleet.

## Second root cause (found by the real run)
Real run 1 (after requeue, `repo capacity` admission) ran on fleet machine g1-m14 and FAILED in 68 s: `Cargo orchestration needs a live local reservation of 1536 MB. The enclosing grant supplies 768 MB (check failed: small).` The nested `repo cargo` reserves its orchestration inside the retained `test-file` grant, but the test-file grant was sized for plain files (768 MB).

Fix: `🔬️test-file/🛂️capacity/🟦️.ts` gets `testFileCargoFloorV1(policy)` (= `cargoOrchestrationMegabytesV1` of the cargo operation) and the gate takes `kind:"cargo"`, booking at least that floor; `🏃️run/🟦️.ts` passes `"cargo"` for `route.mode==="cargo"`. Test added: "a cargo-routed test file books at least the orchestration...". Unit suite after the fix: 35 pass / 0 fail (ran locally, cache endpoint unreachable).

Real run 2 (log `🗑️generated/testfile-real2.log`) ran on g1-m06 (910 s) and got past the grant check (it compiled), but FAILED on infrastructure: `Partition / has only 4.9 GiB free (97.9% used): this command needs 5.5 GiB`, `repo cache gc` exited 1 on g1-m06. That is a worker disk problem, not a test failure; no test result was produced.

Real run 3 (g1-m10) and real run 4 (local fallback) FAILED with `Internal error: Undeclared original Repo build selection`: third root cause. The nested `repo cargo ...` that a cargo-routed file spawns is not among the launches declared by the test-file process envelope (`expandBuildBootstrapCapabilitiesV1` only declares the envelope request and its watch/run/dashboard descendants), so `readOwnedBuildInvocationV1` refused it. Runs 1 and 2 never reached that check (they stopped at the grant and disk gates before it).

Fix: `🏃️run/🟦️.ts` exports `testFileDeclareLaunchesV1`, which adds `["repo",...buildOperationArgumentsV1(selection.arguments)]` to the capabilities' launches for cargo routes; line 174 uses it. Test added ("a cargo-routed file declares the nested repo cargo launch..."). Unit suite: 36 pass / 0 fail on g1-m01 (`🗑️generated/testfile-unit3.log`).

Real runs 5 and 6 were cancelled / broken by other agents' work (a foreign cargo:test killed my process tree; a half-edited `paceHostWardenV1` export). Real run 7 got past the launch check and compiled, but ran locally and hit its time limit (1199 s, 227 units compiled here, 0 offloaded) because the remote attempt on g1-m01 failed before a verdict: fourth root cause. `readTestFileVitestOwnersV1` loaded the Vitest config of the `foreignProjects` for EVERY file, including `.rs`, and the worker has no `vitest` package (`Cannot find package 'vitest'`, status 2).

Fix: `🔬️test-file/🧪️vitest/🟦️.ts` skips files whose extension is not a Vitest-runner extension (`rules.runners`). Test added ("a Rust or Go file never loads a Vitest config..."). Unit run of the whole test-file suite after this fix: queued (`🗑️generated/testfile-unit4.log`), then real run 8 (`🗑️generated/testfile-real8.log`).

Note: another session also writes `🗑️generated/testfile-real8.log`-style names; check mtimes. A foreign run on g1-m10 showed `ENOENT node_modules/ajv` ("Native Cargo owner preparation failed"), a worker provisioning issue not caused by these fixes.

## Fifth fix (orchestration floor from the unit hint)
Run 9/10 (local fallback, 1536 MB admit grant) failed `needs 1654 MB, enclosing grant supplies 1536 MB`: the nested cargo's orchestration grows with the unit count its class last planned (`readCargoUnitsHintV1`). `testFileCargoFloorV1(policy,directory,args,environment)` now computes the floor exactly as the nested admission does (same lineage via `parseBuildInvocationV1`/`buildCapacityAskV1`), and the capacity gate takes the nested cargo arguments. When the outer grant is the admit.sh grant (as here), it must be at least that large: use `admit.sh 2048` for cargo roots (1536 is too small once the hint is warm). Unit suite: 38 pass / 0 fail.

## Real run results so far (commands-authority root)
- Run 11 (`🗑️generated/testfile-agent-run11.log`, admit 2048): ran on fleet machine g1-m01, got through admission, snapshot, vitest skip, launch declaration and compiled 274 units, then hit the test-file time limit (1234.8 s; native budget 900 s stretched) with `0 offloaded`. No test verdict yet (not passed, not failed on a test).
- Cold compile of the CAD editor dependency closure exceeds the native test-file budget on a cold worker cache; warm caches should shorten later runs. Run 12 (`testfile-agent-run12.log`) is a retry on the warmer cache.

## Not verified
- A passing `commands-authority` through `repo test-file`: pending run 12. Policy question left open: whether `native.budgetMs` (900 s) should grow for cargo roots on cold caches.

## Direct integration modules

The CAD load-budget source is a literal direct `#[path]` module of the `cad_editor_import_media` integration root; it is absent from the editor library graph. The old selection only compared `[[test]].path` directly and consequently selected `--lib` for this file. The runner now uses the existing Rust module parser to check unconditional direct literal path modules in declared integration roots, preserves exact-root precedence and refuses multiple matching targets with a bilingual error. The language-neutral fixture includes direct, ambiguous and exact-root cases plus comment, string, nested-module and conditional decoys; the Python TOML oracle independently reads manifests and uses fixture-declared ownership. Conditional compilation, nested module graphs and macros remain outside this narrow route.

The canonical focused runner remained idle for over five minutes after capturing snapshot `b39edafae41e`, with no test child, so its own process tree was stopped. The same runner's focused routing test passed via pinned Bun and Python 3.12 under a 384 MiB repository capacity grant: 1 pass, 45 assertions (`🗑️generated/testfile-parser-focused.log`). A full direct Bun attempt with the system Python failed because that Python lacks `tomllib` and also had full-tree failures; it is not a full-suite pass. The actual `repo test-file --dry-run` against the CAD load-budget source passed on `b39edafae41e`, selecting `--test cad_editor_import_media`, with its 289 used files unchanged (`🗑️generated/cad-load-budget-parser-dry.log`).
