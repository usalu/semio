# Closure retirement window expiry leak

## Verdict
A leak existed in the current code, but not where the stack suggests. The class identity is preserved on every path, and `retireOptionalGroupsHeadroomV1` catches `ClosureRetirementWindowExpiredV1` at its outer try and returns `{partial:true}`. The driver result was therefore already right. The leak is a side effect on the owning scope.

## Paths traced
- `check(proof)` throws the expiry when `proof.captureDeadline` is set and `performance.now()` has passed it.
- `captureClosureProof(image,custody,deadline)`:
  - `check` runs in the ancestry, directory and scan loops.
  - It runs in the `request` and `deferred` callbacks of `runClosureReadCohortsV1`.
  - The outer `catch` only sets `proof.live=false` and rethrows the same instance.
- `closureProof(token,...,deadline)` runs `recheck` with the deadline and rethrows unchanged.
- `invalidateGroup` calls `closureProof`, `check`, `namespaceWriter` and `captureClosureProof` with the deadline.
  - `withRepositoryBuildGraphMaintenanceWriterV1` rethrows the same instance.
- `closureReadFailureV1` wraps only worker-reported failures, never callback errors.
  - Callback errors take the `throw failed?primary:error` path with the same instance.
- `retireBuildGraphOptionalGroupsHeadroomV1` runs the groups driver first and returns early on `partial` or `refusal`.
  - The graph headroom callers in `🏗️build/📥️inputs/💾️storage` only see the resulting value.
  - No other code outside the driver passes a deadline.
- The member retirement (`retireCommittedGroupMembersV1`) breaks on its own deadline.
  - Its `check` calls run with `captureDeadline` undefined, because `closureProof` restores the previous value.
- `instanceof` across worker boundaries is not at risk. The worker is a child process that only exchanges JSON, and all callbacks run in-process in the same module instance.

## The leak
`captureClosureProof` runs inside `withOwnedCommandChannelV1`. That call goes through `startCapture` and `withIssuedResourceOperationV1`, which is `track(...)` in `🧭️routing/📥️invocation/🏃️process/🟦️.ts`.
- `track` records any rejection of a tracked operation as an unexpected scope failure.
  - It exempts only `ResourceLoanDeadlineExhaustedV1` and `CallerAnswerV1`.
  - A recorded failure sets `accepting=false`, pushes onto `failures`, and `settle` later rethrows `failures[0]`.
- A throw from the `request`, `accept` or `deferred` callback propagated through the body of the channel. That rejected the tracked work.
- The driver still returned `partial:true`, but the owning resident scope was already marked failed. It closed admission and its `settle` rethrew the expiry ("Error: Optional graph retirement window expired during closure capture").
- `IncompleteClosureRefusalV1` thrown from the `accept` callback took the same path, although the driver returns a refusal for it.

## Fix
- `📡️session/🟦️.ts`: `runClosureReadCohortsV1` takes an optional `expected(error)` predicate.
  - Caller callbacks run through a `guarded` wrapper.
  - An expected error ends the cohort through the existing `refuse` path. That path closes the channel and ends the body normally, and the same instance is rethrown outside the tracked operation.
  - Unexpected errors still propagate as before.
- `🧾️closures/🟦️.ts`: `captureClosureProof` passes `error=>error instanceof ClosureRetirementWindowExpiredV1||error instanceof IncompleteClosureRefusalV1`.

## Tests
`🧪️tests/🪟️window/🟦️.ts`:
- The actual `runClosureReadCohortsV1` with mocked channel ports:
  - With `expected`, the channel body does not reject, the channel is closed, and the same instance is rethrown.
  - Without `expected`, the body rejects. This is the old leaking behaviour.
- The actual `retireOptionalGroupsHeadroomV1` with a `captureClosureProof` that throws the expiry returns `{retiredBytes:0,retiredFiles:0,partial:true}`.
