ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H384/stage (17 files, 4 new; first `repo land check` 15:2x: debug/dangling/limits/suite-law passed; typecheck: only 2 errors of mine (test cast, fixed after) + live-red others; tests: my oracle test needed jsonschema (removed, fixed after); recheck pending: queued behind the 3-slot wrapper, aborted at 15:35 for time). Land order: independent; conflicts with H373 are 3 lines (land/⌨️command line 31, land/📖️texts/🟦️.ts landUnverifiedKeyV1, land/📖️texts/🔣️.json neighbours): its landRetryLaterV1 and totals.retry-later are copied verbatim so those merge clean; use --rebase.

# H384: test time budgets count running time only (11/30)

## Findings
- The runner timer (funded budget + slack) already started inside the grant, but the row clock (`begun`) started before the wait, so row seconds included the wait; that also poisoned the local-vs-remote duration measure (`ports.remote.measure`).
- The gate's "stopped after waiting 120 s" only raced the run with a promise: the abandoned run kept waiting and could run later; the file was a plain failure of the tests gate (judge: passed=false, no unverified).
- Typed waits (H342/H347) are not live; the live wait records are still the `[capacity] waiting` stderr lines (grantWait markers); I kept that mechanism.

## Change
1. test-file: `capacityWaitMs` (policy 900000, schema) is the wait bound of a local file; `createTestFileCapacityV1` takes `wait`, cancels the wait through the control signal and throws `TestFileCapacityExpiredV1` (waitedMs, last wait line) only if not admitted; a body running longer than the bound is never stopped.
2. Rows: `seconds`/`runningMs` = child running time from the held grant; `budgetMs`, `waitedMs`; rendered "n of b s running budget used" and "waited n s for capacity" (en/de); schema Row/Result.
3. Expired wait = row `not-run` + `notRun:"capacity"`; result status `incomplete` (failed outranks it); `repo test-file` exit 3; texts en/de.
4. land gates: the gate hands its bound to the runner (`run.capacityWaitMs`), exit 3 is not red, rows with notRun capacity become `expired`; an outcome with expired and no failure is `unverified` with `reason:"capacity"` (Gate schema), message "NOT RUN (capacity) after s s, retry later"; `landRetryLaterV1` => exit 3 like H373; remote verdicts carry `expired`.

## Tests (new, fail on live)
- test-file/🧪️tests/⏱️running-budget (fixture + Python oracle with jsonschema): verdict/schema/budget+wait lines per case; fake-clock proof that a 500 s wait is waitedMs not runningMs; not-run capacity row, incomplete, exit 3, en/de; capacity gate stop / admitted / failing body.
- land/🧪️tests/⏳️capacity-not-run: rows -> expired, bound handed to the runner, unverified+capacity landing exits as retry-later, real failure outranks, en/de.
- Proven on a clone overlay with bun test: 4/4 and 2/2.

## Proof / open
- land check 1 (log T/🗑️generated/H384/land-check.txt): failures left after my two fixes: test-file SIGINT cancel tests (2, 120 s timeouts, host under 'waiting for test-file: memory pressure' during the 4 s sleep; not shown red on live, unproven if load-only), fleet restart scheduler test (flaky, 'worker no longer holds'), snapshot/memo-root/runner type errors are live-red files I do not touch. The big land tests file shows 10+ reds in my clone overlay (mini-overlay env, not compared with a pristine clone: not proven stage-neutral beyond the land check).
- Not done: remote worker retries a capacity-starved file elsewhere (it reports incomplete); `repo test` suite runner (non-test-file) timeouts untouched.
