# Test File Suite Membership

The CLI filters suite-owned files out of Vitest configuration discovery with `testFileSuiteMembershipV1`, but the named export was absent. The intended membership contract is the same first matching table and `expandProcessTestSuiteV1` selection as `routeTestFilesV1`; Python oracle files take the oracle route and declared helpers are refused, so neither counts as suite membership. The missing predicate was restored at the routing owner, without changing suite selection or the CLI contract.

The targeted membership/route test failed at import before the fix and passed afterward with six assertions, including a real process-suite member, an unowned file, a helper and a Python oracle. Live `repo test-file --dry-run` now routes the component-pass parent test to the `process:native-build` suite. The supported isolated test run captured source `sha256:fd65e0936552` and is queued at the host-capacity gate requesting 768 MB; it has not executed.

## Issued Component-Pass Test Result

The original queued request was admitted and ran against source snapshot `sha256:fd65e0936552`; the runner confirmed that the tested file remained unchanged on the live tree. The file finished with **4 passes and 1 failure**, exit 1. The newly added final-only single-pass case passed in 5042.96 ms, as did the explicit per-unit growth case and the above-grant broker growth case. The existing first-local-final case failed after 20214.38 ms; its fleet variant passed. The detailed error was truncated in the returned tool output and no retained copy was found in the ticket output directory.
