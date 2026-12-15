# Contained Component-Pass Retry (2026-12-14)

## Result
A component-pass tempfail retry reran nothing because the second `withContainedIssuedResourceControlV1` was refused. The refusal comes from work a failed attempt tracked on a scope above itself. Fixed in the invocation module: work started inside a contained attempt now joins that attempt, wherever its owner scope sits.

## Mechanism (verified by test)
- `track(owner, run)` walks `owner -> parent -> ... -> birth`. A rejected work sets `accepting=false` and `failures=[error]` on every row of the chain **up to the first `contained` row** (`sealed`). Work tracked below the contained child therefore stays in the attempt, which is why the existing contained tests pass.
- Work tracked on a scope that is **not** beneath the contained child (the captured outer control `control` of `withRepositoryCompilerStoreV1`, a control derived from it, a `birth` track, a body resumed from an `AsyncLocalStorage.snapshot()` taken before the attempt) walks the chain through the enclosing scope and never meets the child, so its failure closes the enclosing scope.
- The retry then calls `track(original, ...)` for the second attempt, which throws `OriginalAdmissionClosedV1` ("Original operation admission closed"). `componentPassTempfailLinesV1` returns `undefined` for it, so `retryOnTempfailLinesV1` stops and rethrows. `settle`'s `firstFailureV1` swaps the closed error for `owner.failures[0]`, the original failure. This matches launch 26 (report line for run 1, nothing after, original error surfaces).
- Alternative hypothesis (`control.signal` aborted with the failure): ruled out for the mechanism. A contained child has `requestedMilliseconds=0` and shares its parent's signal, a failed attempt aborts nothing, and the new test asserts `parent.signal.aborted===false` after each failed attempt.

Reproduction (`tests/☣️retry-after-tracked-failure`, test "work tracked on the captured parent control ..."): before the fix attempt 2 failed with `Original process admission closed - first failure: stale source` (and printed the "First failure:" notice). Conditions:
- inside the attempt, an operation on the captured parent control that throws: refused, before the fix;
- an operation on a control created from the parent (`createRequestedIssuedResourceControlV1(parent,0)`): refused, before the fix;
- an operation resumed from an older async-context snapshot: refused, before the fix;
- the same failure tracked below the attempt child: works (already pinned).
- A failure thrown through the parent control **outside** any attempt still closes it (new test `an uncontained failure ...`), so containment stays the only way a retry reruns.

## What escaped in the real build (honest status)
Could not be observed at runtime (no real build run, no cargo). Static findings in the attempt body of `driver-stages/🟦️.ts` line 275:
- `captureComponentProductLeaseTaskV1()` (line 235) snapshots the whole async context **before** the attempt and runs `withDescribe`, `withBrowserLeaseTask` and `jobAttempt` bodies in it, i.e. outside the attempt's contained context. This is the one deliberate escape route in the attempt body; confirmed it drops the contained context.
- Closures of the outer lane scope (`control` from `withRepositoryCompilerStoreV1`, `store.control`, `lane.recoverStorage`/`growStorage`, `options.control` of the release emitter) can reach the enclosing scope too.
- The log has no "First failure:" notice at the end, so I cannot prove that the replacement path (not an earlier rethrow of the original) produced the surfaced error; both end in the same visible symptom. The fix removes the whole class, so which closure it was no longer matters.

## Fix
1. `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts`: new `lineageV1(owner)`; `track` uses it for the admission check, pending sets, failure recording and cleanup. Inside a contained attempt, a chain that meets the attempt's ancestors is cut there and continued through the attempt, so the attempt is joined, sealed and failed instead of the enclosing scope. Outside attempts, or for owners beneath the attempt, the chain is exactly as before. New export `captureContainedAttemptV1()`.
2. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🔒️lease-task/🟦️.ts`: the captured product lease task re-enters the calling attempt (`captureContainedAttemptV1`) after restoring its snapshot. `driver-stages/🟦️.ts`, the warden retry, the out-of-space retry and the tempfail retry are unchanged.
Behaviour note: work started in an attempt that tracks on the enclosing control after the attempt has settled is now refused as closed (it belongs to the dead attempt) instead of landing on the enclosing scope.

## Tests
- Added: `...invocation/🏃️process/🧪️tests/☣️retry-after-tracked-failure/🟦️.ts` (2 tests, 3 routes: parent, derived, snapshot; plus uncontained-still-closes) and `...plugin/📦️model/🔒️lease-task/🧪️tests/🟦️.ts` (1 test). No JSON fixture: the area's rows are code-level scenarios.
- Run one file at a time with `repo tools exec --light bun -- test`: warden-retry (`native-build/🧪️tests/warden-retry.test.ts`), admission tempfail, component-pass tempfail, failure-diagnosis, all 28 invocation test files, lease-task. 152 passes in total, all green except 5 failures that are unrelated: they fail identically with the new `lineageV1` switched off (profile, settlement, 2x canonical cleanup clock = Node child cannot load the module / "Original parent Script process invocation required"), and `owned-cancellation` "a cancellation listener that throws" which asserts source text of `terminate` that someone else changed in the same file (`endProcess("SIGTERM",143);}}` vs the new `code` variable).
- The `repo` runner states the live tree changes are not promoted into the sealed snapshot; the tests ran against the live files (the new tests failed before and passed after the edit).

## Open
- Real launch not rerun (no cargo allowed, dev launch running); the next launch with a tempfail should print "run 2" and rebuild.
- The 5 failing tests above belong to others' concurrent work (`terminate`/receive changes) and need their owners.
