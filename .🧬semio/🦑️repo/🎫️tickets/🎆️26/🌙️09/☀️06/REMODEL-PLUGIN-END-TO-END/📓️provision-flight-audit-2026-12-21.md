# Provisioning flight fixture audit

Run `20261221T111333791Z-85211-g2c8h3` failed the registry test with two calls rather than one. The fixture injects a `flight` property that is absent from the current `DependencyProvisionPortsV1` and never called. It constructs separate port objects and uses non-digest stamp values, so the exact in-process flight binding refuses to join them. Its fake `run` does not invoke the real `repo dependencies ensure` child. The separate `provision-flight.test.ts` worker also replaces that child with a fake, so it does not establish current cross-process owner semantics.

A faithful repair must exercise the actual dependency-ensure coordination and stamp recheck in distinct processes, with controlled provisioning at its real ownership boundary. Replacing the failed assertion with a shared same-process flight would not test cross-process behavior. No production or test source was changed, and no new test execution was performed.

## Cross-process dependency lease coverage

Removed the obsolete registry mock assertion in `🎛️commands/🗂️registry/🧪️tests/🟦️.ts`. Added `⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧪️tests/writer.ts` and a focused test in the neighboring `🟦️.ts`. Two real child processes use the production build lease; the follower first observes absent readiness, then coalesces on the shared readiness marker before the owner releases the lease. No package installation runs. The test covers the lease protocol rather than full dependency installation or root stamp persistence.

Before removal the old selected test failed expected 1, received 2 (run `20261221T121554088Z-32373-vsmri2`). The new selected test passed (run `20261221T121636751Z-34075-byyy93`); the retained registry drift/failure test passed (run `20261221T121709662Z-35440-w9a7aw`).

## Failure and cancellation at the lease owner

Retired the obsolete registry `provision-flight.test.ts` and `provision-flight-worker.ts`: their fake child bypassed the dependency lease, and their stamp keys were invalid. A whole tracked-repository fixed-string search found only their self-reference and two historical ticket notes; no live source depended on either file (run `20261221T122209037Z-48667-5dvh8g`).

The dependency concurrency writer fixture now also tests a failed owner releasing its real lease without publishing readiness, followed by a waiting successor acquiring it, and cancellation of a waiting child with the real lease ports and an AbortController. The focused real-process ready, failure and cancellation cases all passed (run `20261221T122117553Z-46405-5ssvh4`, three tests). This verifies lease behavior, not a full package installation or actual stamp persistence.
