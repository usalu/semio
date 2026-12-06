ready to land: SR3 (/Users/ueli/semio-wave-sp/1205/SR3/stage, 5 files, after FX18, queued last, precheck OK on the queue without F3b7).

# SR3 (12/05): end the standing suite-law reds

## Red set before (plain live, direct bun, `--timeout 120000`, pinned python 3.14.4): 6 of 24 fail in 3 files, plus the phases test
- process suites: 3 unrouted (`capture/lines/tests/🟦️.test.ts`, `providers/tests/port-declaration.test.ts`, `stdio/tests/input.ts`).
- platforms law: graph-publication (symlink, fixed by LR2b), caching/artifacts (declares symlink,posix-process-control; evidence python3-command,symlink,posix-process-control), build/build-nx-tool (declares python3-command; evidence python3-command,symlink).
- caching suites: 3 unrouted (import-gate, manifest-gate, primary), `budget/tests/🟦️.ts` imports `reader.ts` (aggregation), caching `📋️project.json` `test.dependsOn` unsorted (`test-build-test-rust`), budget class of the Windows native-compiler test (spawns, suite 15 s).
- phases test (`caching/tests/phases`): asserts a runner string that no longer exists.

## What already fixes most of it (queued, not mine)
LR2b (port-declaration, frozen-origin, graph-publication platforms) and FX18 (capture, import-gate, manifest-gate, primary routed; reader split; Windows compiler test moved to the 300 s suite; stdio input helper). So SR3 stacks on FX18 (`after FX18`) and only fixes what is left on that chain.

## SR3 (5 files)
- process suites table: re-adds `providers/tests/port-declaration.test.ts`. FX18's tree drops it although its base (LR2b's tree) carries it, so the chain merge would delete LR2b's line; found on the chain proof.
- caching `📋️project.json`: `test-build-test-rust` moved to its sorted place in `test.dependsOn`.
- phases test: finds `runOwnedBunFilesV1({` and `timeoutMilliseconds:processTestSuiteRunBudgetV1(suite,stretched)` in the runner.
- build table: `build-nx-tool` causes `python3-command`,`symlink`.
- caching table: `bundle/captured-worker/tests/test.test.ts` (new live file, spawns via runOwnedCommand and Bun.spawnSync) routed into the 300 s `law-coverage` suite (same platforms, no causes). Not visible on live before: the budget law stops at the first offender.
- `caching/artifacts` platform wrong: gone on the chain (FX18 moves files), nothing to change.

## Proof (overlay = APFS clone of live `🧰️framework` and `✏️s`, plus LR2b, FX15, FX18 three-way merged, plus SR3; FX15 startup files conflicted and were skipped as unrelated; nice 15 via proof-slot)
- After: process suites, platforms, caching suites and phases: 24 pass; only `only one named nested Repo target is admitted` fails and only because the clone has no CAD reference checkout (it passes on live).
- Not run: a full `repo stage chain` overlay (cold 25 min) and tsc; the only `.ts` change is two string literals in the phases test, which ran.
- No live file touched. Scratch (overlay, scripts, logs) is in `/Users/ueli/semio-wave-sp/1205/SR3`.

## Findings
- `precheck/conflicts.py` crashes with `IndexError` (line 73, `r[1]`) when it reaches F3b7 in queue order, so no verdict is printed for any line after it. I ran it on a copy of the queue without F3b7: SR3 OK.
- FX18 should be restaged on its own base so it keeps the port-declaration line; SR3 covers it meanwhile.
