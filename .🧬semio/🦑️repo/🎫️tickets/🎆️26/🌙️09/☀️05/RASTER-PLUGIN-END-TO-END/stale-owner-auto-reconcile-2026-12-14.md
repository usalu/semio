# Stale owner manifest escaped the registry follow (2026-12-14)

Run 20261214T000905077Z-90732-575s2r failed with `BUILD_OWNER_MANIFEST_ABSENT` as an unexpected resident-service failure.

## Root cause
`staleOwnerManifestFailureV1` builds a typed `RepoError` (`refuseBuildV1`). By design its `message` is a machine line (`invalid build.graph.build-owner-manifest-absent-required-by-stale {json}`), not English prose. Everything that decides whether the registry follow takes over matched the prose prefix `Build owner manifest absent: ` against `error.message` (or the owner entry `reason`, taken from `message` too):
`registryFaultReasonV1` / `registryPendingFailureV1` (owner-isolation), `registryFaultTextV1`, `withOwnerRegistryCustodyV1` and `vanishedOwnerRootsV1` (registry-follow). None matched, so the failure was not contained as a registry invalidation, was never followed (vanished row dropped, retry), and surfaced as an unexpected failure. The existing stale-manifest tests had silently gone red (4 failing) for the same reason.

## Fix
- `🛟️owner-isolation/🟦️.ts`: new `faultTextOfV1` renders a typed refusal in English from its catalog (`errorTextV1`); used by `causeOf` (owner entry reason) and `registryPendingFailureV1`.
- `🧭️registry-follow/🟦️.ts`: `registryFaultTextV1` and the follow loop use `faultTextOfV1` instead of the raw message, so `vanishedOwnerRootsV1` sees the prose and the row is reconciled and the read retried.

## Tests
- Stale-manifest tests now assert the rendered text (en, via catalog) and the vanished roots: 7 pass.
- New regression in registry-follow tests: untracked owner whose manifest vanished, typed failure thrown, row dropped, retry settles (2 attempts), de text checked: 17 pass.

## Owner-isolation unsettled case (follow-up)
The failing case "rows that keep changing through every round name the unsettled failure" (expected `unsettled`, got `foreign`) was not caused by `faultTextOfV1`. `observeOwnerWithRetryV1` throws `churnOfFailureV1(path, ownerFailure)` for the unsettled decision: a typed concurrent edit (exit 75) whose `cause` is the unstable owner failure, whenever a changed row path is found. The test harness classified only a bare `OwnerFailure`, so the typed churn wrapper read as `foreign`; the retry decisions (and the Python oracle) were right. Fix: the harness in `🛟️owner-isolation/🧪️tests/🟦️.ts` unwraps the cause of a concurrent edit before classifying. Production code is unchanged.

## Final results
owner-isolation 26 pass, stale-manifest 7 pass, registry-follow 17 pass.
