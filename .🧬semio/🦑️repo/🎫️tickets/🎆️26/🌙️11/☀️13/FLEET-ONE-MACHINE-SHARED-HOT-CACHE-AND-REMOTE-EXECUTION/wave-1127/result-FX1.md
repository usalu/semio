ready to land: /Users/ueli/semio-wave-sp/1204/FX1/stage-a (FX1a, after FR2), stage-b (FX1b, after FV2a), stage-c (FX1c), stage-d (FX1d, after CL2)

# FX1 (12/05): live reds in remote-operation, command test, selection and isolation

Precheck prints OK for FX1a..d. 7 files, no more than 3 per stage. Overlay (live only, then stage layers) removed; live not edited.

## FX1a: the 7 remote-operation reds (and 5 CAD budget reds): code was wrong
- Root cause: `awaitCheckoutRevisionV1` bounded its whole observation with `runBoundedOffloadPhaseV1(..., milliseconds: wait)`. With `waitMilliseconds: 0` (the tests' "do not wait") the phase deadline is already spent when the work returns, so even an instantly held replica ends as `timeout`, and the answer falls back to the initial `behind / no cut published`. The worker then refused ("replica-behind") every request.
- Fix (replica module, stacked on FR2's tree file): a zero wait observes exactly once, bounded by the replica observation bound (`wait.replicaMilliseconds`, 8000) like every other replica read. A positive wait is unchanged, so "an outstanding observation respects its deadline" still holds.
- Test: new `zero-wait.test.ts` with hand-written vectors in `zero-wait.json` (6 cases, once-observed, never slept). Red before ("Expected - 1, Received + 3"), green after.
- Before: remote-operation `🧪️tests/🟦️.ts` 7 fail, `cad-budget.test.ts` 5 fail. After: remote-operation + checkout-test + command tests 69 pass, 1 skip, 0 fail; `.test.ts` files 29 pass.
- Note: `cas-recovery.test.ts` "fleet CLI ... refused-log notice" fails only when `SEMIO_TEST_ARTIFACT_DIR` is unset (direct bun); the runner sets it.

## FX1b: the 3 command-test typecheck errors: test fixtures were stale
Stacked on FV2a's tree file. Fixture `ship` returned `declined:"unavailable"` (not an `OffloadReasonV1`; now `infrastructure`; the fault code asserted is made by the client, unchanged), a ship result without `files/bytes/uploaded` and with a void `repair`, and `toBe(row.value)` compared a platform enum with a string. Stage-restricted tsc over the file: 0 errors (3 before).

## FX1c: `🧭️selection/🧪️tests` suite red on live: test was stale
- The test extracted the watch predicate from the source by AST (`global` variable) and the whole module threw "Unique actual watch event predicate required" at load, so 0 tests ran. Production had since turned the predicate into the `selectedByRoot` closure (selected or global), and the extracted `selectBuildTasksV1` has dynamic `import("./🏃️run-many/🟦️.ts")` that cannot resolve from the test directory.
- Fix: production exports the same predicate as `watchEventSelectedV1` (pure, behaviour unchanged; the closure calls it). The test calls it directly and checks `selected || global` against SQLite (both `global` and `selected` columns), and rebases the relative dynamic imports of the extracted source to file URLs.
- Before: 0 pass, 1 error at load. After: 6 pass, 0 fail.

## FX1d: CL1/CL2 "never widens its authored body timeout": test was load-dependent
The child funds its 2000 ms body through `stretchedBudgetMillisecondsV1` (load stretch, by design), but the body slept a fixed 2500 ms; at load 47 the funded budget exceeded it, the child passed, and the parent expected a rejection. Now the body waits for the abort of its funded budget and asserts the abort comes within funded + 2000 ms. Stacked on CL2's tree file. Before: fail identical on live; after: 11 pass, 0 fail (16 s under load).

## Not done / follow-ups
- `🧭️selection/👁️watch/🧪️tests` (3 + 13 phase failures) fail identically with and without FX1c (need the native receiver); not touched.
- CL2's 8 other test-file failures were not examined.
- Not run through the land gate.
