# Typed CAS Recovery

Typed operation shipping now uses the existing checkout content recovery wrapper, exported from its existing owner. The action and its repair closure use the same wrapper; output and streaming reads still use raw content. No scheduler submission retry, upload deadline increase, generic timeout change, or remote dispatch was introduced. The wrapper retries only replayable missing and byte writes on its existing bounded transient-error policy, respects cancellation, and excludes HTTP 507 and streaming writes.

The typed test runs the real typed operation shipping path with the existing neutral checkout recovery fixture and a SQLite oracle. Transient missing and write failures recover; cancellation, sustained outage and HTTP 507 prevent submission. A simulated action repair confirms transient missing and byte writes recover while execution is invoked once. A separate check verifies stream writes and reads are not retried. The typed test was red before the change and passed three tests with 28 assertions afterwards. The existing checkout CAS recovery suite passed one test with 26 assertions. No heavy build was run.

The observed terminal text `upload` means the upload phase timed out. These tests do not establish that the timeout was caused by the transient failures covered here. The generic late-success upload lease issue was not changed.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/cas-recovery.test.ts`

## Combined verification

The typed operation, ranking, typed CAS recovery, checkout CAS recovery, and generic phase and transport timeout suites passed together.

```text

 47 pass
 0 fail
 503 expect() calls
Ran 47 tests across 5 files. [17.71s]
```
