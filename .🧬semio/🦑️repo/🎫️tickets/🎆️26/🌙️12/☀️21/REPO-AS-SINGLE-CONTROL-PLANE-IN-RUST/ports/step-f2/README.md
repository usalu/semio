# step-f2 (tests only)

`sh apply.sh` checks, `sh apply.sh --apply` applies. After `step-f`.

- `🌐️platform/🧾️failure` law finds the guard again (it reads `phase` from a local): 1/1.
- `recovered-mounted-reader` law provides the backend lookup port: 2/4.

Left red, these need the design owner, not a new expectation:

- `recovered-mounted-reader` (2): the law says only the directory backend lends a recovered or funded mounted child; today
  only `🍎️mounted-image` advertises both, the directory backend neither. `withNativePlatformRecoveredMountedChildV1` has no
  caller outside the platform module.
- `retirement-route.test.ts` (4) reads `withNativePlatformFundedRetirementChildV1`, and
  `🧱️fixed/successful-cleanup-custody.test.ts` (1) reads `withFixedFundedMountedSuccessfulCleanupV1`. Neither function
  exists any more. Both laws are candidates for removal with their data files; nothing was removed here.
