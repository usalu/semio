# Uploader test failures (2026-12-15)

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/` (short: `fleet/`).

## Runs
- `repo test-file fleet/📌️pin-plan/🧪️tests/🟦️.ts`: 3 pass, 0 fail (exit 0). Output: `🗑️generated/uploader-dec15/pin-plan.txt`.
- `repo test-file fleet/📤️uploader/🧪️tests/🟦️.ts`: 15 pass, 5 fail (exit 1). Output: `🗑️generated/uploader-dec15/uploader.txt`.

## Verdict
None of the 5 failures is caused by the pin-plan change. Four trace to one pre-existing defect (`offered` policy missing from the fleet schema). One is a test typo. One is not yet explained but its path does not touch the pin.

Pin-plan change scope, for reference: it adds `uploader.pinMaximumBytes` to `fleet/🧬️schema/🔣️.json` (HEAD has only `pinMaximumJobs` in that area) and replaces the job-count pin with `planSpoolPinV1` inside `pin()` (`📤️uploader/🟦️.ts:242-246`). It does not add or change any `offered` key or the `offeredV1` / `markOfferedV1` code.

## Failing tests

### 1. "while the cache is unreachable a queued unit waits untouched ... counted as expired"
- Failing assertion: `📤️uploader/🧪️tests/🟦️.ts:135` `expect(offeredV1(root,"b".repeat(64)),...).toBe(true)` got `false`.
- Cause: `offeredV1` (`📤️uploader/🟦️.ts:38-42`) reads `fleet.offered.failedMilliseconds` / `fleet.offered.settledMilliseconds`. `fleet` is `FLEET_POLICY_V1` (`🪪️identity/🟦️.ts:14`), i.e. `schema.definitions.Policy.const`, and that schema has no `offered` block (grep: 0 hits in `fleet/🧬️schema/🔣️.json`, both in the working tree and at HEAD). The access throws a TypeError, which the `try/catch` at `📤️uploader/🟦️.ts:42` turns into `false`. So `offeredV1` returns `false` for every unit whose marker file exists.
- Pin-plan related: no. Pre-existing.

### 2. "a unit as large as the fleet cache admits is shared ..."
- Failing assertion: `📤️uploader/🧪️tests/🟦️.ts:234` `expect(fleet.limits.maximumEntryBytes).toBe(Math.min(server.maximumEntryBytes, Math.floor(server.maximumBytes/2)))`: expected `NaN`, received `1342177280`.
- Cause: test typo. `policy.remoteCache.server` (`🏗️build/🔣️policy.json`) has no top-level `maximumBytes`; it is `server.sizing.maximumBytes` (549755813888). So the expected value is `NaN`.
- Suggested fix: `📤️uploader/🧪️tests/🟦️.ts:234`, use `server.sizing.maximumBytes`. With that, expected = min(1342177280, 274877906944) = 1342177280, which matches the received value.
- Pin-plan related: no.

### 3. "CLI signals join the uploader before returning status and preserve its job"
- Failing assertion: `📤️uploader/🧪️tests/🟦️.ts:355` `expect(releases).toBe(1)`: expected `1`, received `0`.
- Analysis: `releases` counts `/release` HTTP calls to the proxy (test line 352), i.e. the fleet claim release sent by the child worker. The test kills the child (`SIGTERM`/code) while it is stalled in a 500 ms HEAD lookup, and expects its finally to issue the release. It is not about the CAS pin: the test body contains no pin call, and `releaseCasPinsV1` (`📤️uploader/🟦️.ts:342`) is a local store operation, not `/release`. The cause is not confirmed. Likely the child is killed before its release path runs (timing), or the signal handling skips the release.
- Suggested next step: inspect the child's signal handler and the release in its `finally` (`📤️uploader/🟦️.ts` near 342, and `📜️script.ts` for `fleet-upload`), and run the test alone with the child's stderr captured.
- Pin-plan related: not by code path. Unconfirmed as pre-existing.

### 4. "an offer whose entry is gone ends once as upload-entry-gone ..."
- Failing assertion: `📤️uploader/🧪️tests/🟦️.ts:377` `expect(offeredV1(root,key)).toBe(true)` got `false`.
- Cause: same as test 1. `markOfferedV1(root,job.key,"failed")` / `"settled"` writes the marker, then `offeredV1` throws on the missing `fleet.offered` policy and returns `false` (`📤️uploader/🟦️.ts:38-42`, markers written at 280, 295, 297).
- Pin-plan related: no. Pre-existing.

### 5. "a settled unit is offered again after the lifetime of the mark ..."
- Failing assertions: `📤️uploader/🧪️tests/🟦️.ts:389` (first element `offeredV1(root,settled,now)` expected `true`, got `false`) and `:392` (the `toEqual([true,false])` check).
- Cause: same as test 1. Lines 392-393 reference `fleet.offered.*` directly, so they also fail with the schema as is.
- Pin-plan related: no. Pre-existing.

## Suggested fixes (in order)
1. Add the `offered` block to `fleet/🧬️schema/🔣️.json` (`Policy.const`), with `settledMilliseconds` and `failedMilliseconds` (`failedMilliseconds < settledMilliseconds`, which test line 393 asserts). This fixes tests 1, 4 and 5. The values are a design choice and need an owner decision.
2. Fix `📤️uploader/🧪️tests/🟦️.ts:234` to `server.sizing.maximumBytes` (test 2).
3. Investigate test 3 separately (child release path on signal).

## Observation (not a failure)
- `planSpoolPinV1` (`📌️pin-plan/🟦️.ts`) orders jobs by spool `name`, while the `PinJobV1` doc and the rule text say "oldest first" (`queuedMs`). These agree only if spool names are time-ordered. The pin-plan vectors pass because their names happen to be ordered as their `queuedMs`. Worth a decision: sort by `queuedMs` (then name) to match the documented rule.

## Fix and result (2026-12-15, uploader-fix)
- `offered` policy block added schema-first (`settledMilliseconds` 604800000 = 7 d, `failedMilliseconds` 3600000 = 1 h); `offeredV1` now catches only `ENOENT` (a schema/other error is thrown).
- Test 2: `server.sizing.maximumBytes`.
- Test 3 root cause: `fleet-upload` passed no abort signal and installed no SIGINT/SIGTERM handler, so the signal killed the worker before its `finally` released the claim. Now `manageV1` joins the drain through an AbortController and throws `CommandInterruptedV1(status 130/143, result)`; `runUnitCacheMainV1` prints the partial result and returns the status.
- `planSpoolPinV1` sorts by `queuedMs`, name as tiebreak; Python oracle and JSON vectors updated (new vector: name order contradicts queued order, tie by name).
- Runs: `repo test-file` pin-plan 3 pass / 0 fail; uploader 20 pass / 0 fail. Output in `🗑️generated/uploader-fix-dec15/`.
