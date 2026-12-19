# Short-Root Rust Verification, Cache GC Import, Watchdog Test

## 1. Rust crates of the short-root change (native `cg.sh`, offline)
- `semio-framework-native-storage-sibling`: green (nothing to run, 0 tests, the 8-hex sibling minimum compiles).
- `semio-framework-repo-cache-budget` (also compiles the three custody modules): the lib test target did not compile (`PartitionBudget.usable_bytes` no longer exists, the usable-bytes concept left with the images) and one test went stale. Fixed in all implementations:
  - fixture `budget-reader.json`: `*.usableBytes` rows removed; Rust test no longer emits the field; TS test no longer filters it.
  - TS `directory-reader.test.ts` reads the ledger for `"linux"` and its SQLite total skips `darwinCompilerParent` (the fixture is the linux view, the Rust twin already projects for linux).
  - Rust `published_sizes_preserve_budget_headroom_and_per_partition_fallback`: the fallback came from the `usable_bytes` check; with it gone a 32 MiB leases partition is accepted and its logical bytes shrink with it, so the test asserts that.
  - Result: 10 pass, 0 fail (including `darwin_compiler_parent_lives_below_the_short_root_not_the_checkout`). `directory-reader.test.ts`: 2 pass.

## 2. `createHonestMeasureV1 is not a function`
- Callers: `🏗️build/🛫️plan-preflight/🟦️gather.ts` and `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` (`collectMountedCargoImageV1`).
- Cause: snapshot 775 removed `createHonestMeasureV1` (and the image mount helpers) from `🏦️headroom/🟦️.ts` together with the mounted-image era; both callers stayed.
- Fix: both use the plain `measurePhysicalVolumeV1` / `measureVolumeV1` of the gc module (there is no image to correct for). Also found on the same import path: `converse` of `🦀️native/🟦️.ts` was imported by `🆘️host-free` and `♻️derived` but not exported; it is exported now. Both modules import cleanly under the pinned bun.
- `SEMIO_LANGUAGE=en repo cache gc` still prints the old error: the installed `repo` generation (`~/.local/share/semio/repo/current.json`) runs frozen source, so the fix shows only after the next install (blocker g1-server-920). See the result line at the end of this file.

## 3. Watchdog frozen-time test
- The test file imported `useScriptProcessClockV1`, `scriptProcessProgressAgeMillisecondsV1`, `isScriptProcessHeartbeatTextV1`, `onQuiet`, `createChildOutputProgressV1`. Snapshot 776 had reverted `🐕️watchdog/🟦️.ts` and its schema to the pre-775 state (the replica last-writer-wins race), so the whole file failed to load (blocker g1-server-919, resolved).
- Restored the 775 implementation and schema (clock port, heartbeat patterns, wait state, quiet notice), re-applied the frozen-tree rule on top, implemented `createChildOutputProgressV1` (schema `child-output.json`, fixture and SQLite oracle already existed) and moved the 776 quiet fixture and test to the 775 notice format.
- Frozen-tree rule: a gap between two checks of the timer clock (not of the `now` option, which tests move freely) longer than the check period resets `lastProgress`, `observed` and `treeSince` to now, so a resumed tree gets its full stall period again.
- `bun test` of `🧪️tests/🟦️.ts`, `quiet.test.ts`, `child-output.test.ts`: 23 pass, 0 fail. `🔁️relay` and `👻️owner` pass.

## Left to others
- `lock-settle` test "only completed workspace settlements renew watchdog progress" fails (progress age).
- Budget TS tests about unborn compiler images (7 fail), preflight backend call test, derived reclaim port test and `refusal-source.test.ts` fail on the image removal in flight.
