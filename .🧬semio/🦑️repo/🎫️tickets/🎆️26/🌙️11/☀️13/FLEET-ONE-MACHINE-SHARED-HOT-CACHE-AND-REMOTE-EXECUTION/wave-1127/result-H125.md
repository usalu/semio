# H125: live typecheck drift (A) and H88 restage (B)

Stage (A+B combined, same member): `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H125/stage-h125` (3 files, bases = live at 12:00 on 11/28).
`N` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`.

## (A) Live drift: confirmed, two causes
`repo typecheck` on live `N/🎟️admission/🧪️tests/🏷️history-profile/🟦️.ts` gives TS2345 x4 (70-73): `NativeBuildPassV1.packages` rows are `{name, manifest}`, the test built `{name}`. Fix: the test's `pass()` helper builds `{name, manifest}`.
Second live error found on the way: `N/🧩️component-pass/🟦️.ts(248,45)` TS2345: `CargoProfileSettingsV1.lto` is now `"off"|"thin"|false` (profile file changed 10:32), `unitHistoryProfileV1(profile, lto: string)` got `string|boolean`. Fix: `String(plan.target.lto)` (`false` keys as `+lto-false`, thin stays plain). Both live errors are in no other stage. Typecheck of the staged files plus 46 importers: passed (overlay copy, 245 s). Two other errors elsewhere (not in these files) are not counted by the tool.

## (B) H88 restage
`stage88` was a one-file patch on an old base; I re-applied its diff (base 7e75cb... -> stage tree) onto the current live `N/🎟️admission/🟦️.ts` (clean, includes the H117/H115/H111/H107 tree): `buildSchedulerV1` runs through `createSharedBuildsV1` (`spawnSharedChildV1`, key hash, requester ids, `collectCargoExecutablesV1`).

### The two admission test failures, named
1. `real Cargo through the wrapper: a tight memory budget admits one unit at a time, a roomy one runs as many as the pool holds` (900 s).
2. `(unnamed)` = an unhandled `ResourceLoanDeadlineExhausted` (stack `owned-execution/📥️capture/🟦️.ts:124` via `checkResourceLeaseControl`) thrown 44 ms after failure 1, i.e. the same expired 900 s scheduler-build loan (`schedulerBuildMs` in `📥️tests/🦀️cargo` fixture) surfacing a second time after the test already failed. Not an independent failure.

### Cause: host capacity, not the stage
- Live without the stage, fleet `repo test-file` of the admission test file: 18 pass / 0 fail, 34.6 s (ran on g1-m10).
- The gate runs the file locally in the overlay (offload off). `schedulerBinaries()` there runs `repo cargo --store=shared` for the overlay's scheduler manifest. I ran that exact command in the overlay by hand (killed after 45 s, my pid): it never starts cargo, it sits in `[capacity] waiting ... for cargo-orchestration` (need 1536 MB, spare -2 to -3 GB at load 82-95; `repo capacity status`: -21 GB spare, Activity Monitor 38 GB, graph rebuild 12 GB, two other cargo-orchestration requests waiting 649 s and 1713 s). The queue wait consumes the 900 s loan.
- With the stage code the other 17 tests pass in the overlay (admission broker, history, ceilings), so there is no regression from the shared-build wiring; the shared-build module itself is landed with its own 4 tests.
- The test already asserts ordering through observable state (overlap, `peakRunning`, `admittedMs > requestMs`), not wall time; the only time bound is the 900 s build loan. I did not change it: any shorter bound would hide a real capacity outage, any longer one only delays the red.

### Gate result
`repo land check stage-h125` at 11:44: debug-lines passed, dangling-imports passed, typecheck FAILED only on the live drift (A, fixed afterwards by the third staged file and proven by the overlay typecheck above), tests FAILED only on the two entries above. Not fully green: it cannot go green while the coordinator Mac has no cargo-orchestration capacity (needs the 1536 MB grant within 900 s).

## Findings / proposal for the landing train
- Land when `repo capacity status` shows spare >= 1.6 GB and no cargo-orchestration waiter older than ~5 min; the gate then needs one cold scheduler build in the overlay (the first run in a fresh overlay) and should pass like live.
- Better, structural: the gate should run declared tests that need `repo cargo` on a worker with the overlay shipped (offload is off only because workers would read live); or the scheduler binaries test helper should take its binaries from the shared store keyed by the scheduler crate's content hash instead of by workspace path.
- Unhandled rejection of the expired loan after a failed test (capture 124) deserves its own look; not touched.

## Unverified
- The full gate has not been green with the third file included (re-running costs 15+ min and fails on capacity at present).
- Windows paths of the shared build untouched.
