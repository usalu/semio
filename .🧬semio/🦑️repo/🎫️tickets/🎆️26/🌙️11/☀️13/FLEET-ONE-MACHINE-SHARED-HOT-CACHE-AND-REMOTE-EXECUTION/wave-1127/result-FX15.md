ready to land: /Users/ueli/semio-wave-sp/1205/FX15/stage (id FX15, 8 paths incl. 1 delete, `after` FX9; precheck OK; queued last)

# FX15 - the four reds of the CLI door area end at their causes, and the startup rows lose their clock

Proof: one overlay ~/.l/3f08/boot-FX15 (live + JH1b -> SI1d -> LT2b -> FX7 -> FX9 -> FX15, 3-way merged where bases differ), nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, direct bun --timeout 120000, pinned python 3.14.4, load 50-77. Overlay deleted.

## The four reds
| red (on chain through FX9) | cause | fix | before -> after |
|---|---|---|---|
| Python oracle routing (test-file tests) | environment gap: the locked workspace Python env for the current manifest/lock (key workspace-1f94...) is not synced on this machine (only 3b97..., e887... exist), so `runOracleV1` refused with `run.oracle-environment`. Also the oracle run ignored the explicit `SEMIO_PYTHON` that the one resolver (`withProvisionedPythonV1`) lets win | `runOracleV1` resolves through `withProvisionedPythonV1` (explicit wins, else locked env); the test names its interpreter once in `process.env.SEMIO_PYTHON` (the run reads process env, not the argument) = locked env if synced else pinned test python | red -> green |
| Python oracle SIGINT | same cause (child exited 1 before the sleep) | same | exit 1 -> 130, green |
| cargo floor 1024 vs 1536 | stale expectation: policy `orchestration.floorMegabytes` 1024 (measured 12-05) is the deliberate flat reservation of an unknown graph, `min(fixed, floor)` | test asserts exactly `min(cargo.fixedMegabytes, floorMegabytes)`; capacity docstring says so | red -> green |
| `suites` coverage (unrouted `providers`, `stdio`) | (a) `stdio/tests/input.ts` is a shared helper (imported by two other suites' tests) that was not declared in the table `helpers`; (b) `providers/tests/port-declaration.test.ts` is a second test file in a dir whose test is `tests/🟦️.ts`, routed by nobody | (a) declared as helper; (b) its two extra assertion sets (error texts, designation reads) folded into `providers/tests/🟦️.ts`, file deleted | 1 fail -> 16 pass (with providers test) |

## fleet-door row (and the 4 sibling door rows)
- Cause: `settleMs` killed the child at 1.5 s, and a run to exit read live host state. Measured (door script, real HOME): killed at 1.5 s 198 / 198 / 218 modules; full runs 290 / 282 / 290 (the 8 modules differ by a sidecar of the host).
- Fix: no row has a clock any more (`settleMs` removed from 5 rows and from `load`). Every traced child runs to its own exit in a hermetic environment: no `SEMIO_*` variable of the runner, own HOME / USERPROFILE / APPDATA / LOCALAPPDATA / XDG_CACHE_HOME / TMPDIR. Stderr is read concurrently (no pipe stall). Measured with scratch HOME: fleet status 290 modules / 3.92 MB three times, identical sets; session 119 / 1.18 MB, claim 48 / 268 KB, tools list and tools exec --light 157 / 1.93 MB, identical over 3 runs each. All FX9 limits (312/4230000, 129/1270000, 52/290000, 170/2090000) stay valid (>= 8% above).
- New test: the fleet door loads the identical module set twice and no row declares a clock. No time bound remains, so none is derived from wall-clock time at load.

## Results (overlay)
- Red before (chain through FX9): test-file tests 3 fail (oracle routing, SIGINT, cargo floor); suites test 1 fail (unrouted `providers/tests/port-declaration.test.ts`, `stdio/tests/input.ts`).
- After: whole test-file tests file 47 pass 0 fail; startup law 7 pass; suites + providers 16 pass.
- 5 runs in a row, each: startup law 7 pass / oracle + SIGINT + cargo floor 5 pass / suites + providers 16 pass; all 5 green, 0 fail.
- Stage-restricted tsc (land gate typecheck, 5 .ts files): passed, 0 errors.

## Stage (8 paths, `after` FX9)
Startup test ts (base = FX7 tree) and fixture json (base = FX9 tree); test-file tests, run, capacity; suites json; providers test; delete `providers/tests/port-declaration.test.ts`. Disjoint hunks from queued CL2/TT1b/FV1a2/FV2a2/N4/D1 stages on the shared test-file paths merge in the precheck chain simulation. No live file touched.

## Not done
- `repo dependencies ensure` was not run: the locked Python env of the current lock is still missing on this machine; with FX15 the oracle tests no longer need it.
- Pre-existing precheck conflicts of other stages (SA1g, F2*, RT1e, N3e) are theirs.
