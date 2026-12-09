# Headroom closure check: empty-message failure (reference 96451c5d)

## Root cause
- The throw at `check` (closures `🟦️.ts`) is the `captureDeadline` branch: `throw new ClosureRetirementWindowExpiredV1()`. The other three throws (`!proof.live`, `requireNativePlatformImageWriterV1`, `checkResourceLeaseControl`) all carry messages; only this class was built with no message, which matches the log's bare `Error` header and "First failure: " with nothing after it.
- It fired from the request callback of `runClosureReadCohortsV1` during `captureClosureProof(image, custody, deadline)`, i.e. the optional-group retirement window (`retirementWindowMilliseconds`) ran out mid-capture. That is an expected, retryable condition.
- The working tree already handles it: `retireOptionalGroupsHeadroomV1` catches `instanceof ClosureRetirementWindowExpiredV1` and returns `{partial:true}` (peer in-flight change, covered by the existing window test "an expired capture stops before mutation and returns a partial result"; the owned-execution capture rethrows the same error object, so `instanceof` holds across the channel). Nothing else catches the class. The log's line numbers (40/456/160) do not match the current source (32/~89/44), so the resident service that failed was running a revision without that catch; restart it to pick up the current source.

## Fix
- `closures/🟦️.ts`: `ClosureRetirementWindowExpiredV1` is now exported, sets `name`, and carries a bilingual (en / de) message, so no path can surface it as an empty unexpected failure.
- `closures/🧪️tests/🪟️window/🟦️.ts`: new test asserting the real class is an Error, has its own name and a non-empty, distinct en/de message.

## Tests
`repo test .../🧾️closures/🧪️tests/🪟️window/🟦️.ts`: 9 pass, 0 fail.
