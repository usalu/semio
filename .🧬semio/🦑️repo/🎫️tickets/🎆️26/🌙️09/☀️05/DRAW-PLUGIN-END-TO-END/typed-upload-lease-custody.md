# Typed Upload Lease Custody

The production content client marks successful CAS HEAD checks and uploads with an input lease. The shipper previously created the lease before its missing check and returned a release function only on success. A partial failure could therefore leave acquired leases to expire. Separately, the bounded phase discards a late success after timeout or cancellation, so it could lose the only release handle. Leases expire by policy, but signal cancellation alone does not ensure early release. The transcript’s upload timeout does not establish that either race occurred or explain the timeout.

Each shipment now uses a distinct valid lease holder, preventing cleanup from removing the lease of an identical live action. Failed or cancelled preparation initiates exactly one best-effort release after its parallel writes settle; production missing checks similarly wait for their parallel HEAD requests to settle. Successful shipment transfers release ownership to its caller, and bounded upload callers discard any late result by releasing it. Timeouts and cancellation still return without waiting for cleanup. Cleanup is best effort: unreachable stores, a process crash, or server work outliving an aborted connection can leave leases until their existing TTL. No action submission is repeated.

The deterministic reproduction failed before the fix for partial failure and concurrent identical actions. Six focused tests now pass with 23 assertions, covering partial failure, late preparation after cancellation, independent identical leases checked against SQLite and the server lease parser, late bounded-phase success, draining parallel writes, and idempotent release. The existing bounded-phase test passed (seven assertions), as did both CAS recovery suites (four tests and 54 assertions). An unfiltered timeout suite was stopped after it entered a slower cache probe; its completed tests had passed, but the suite was not completed. No remote dispatch or heavy build was run.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/📜️action/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/lease-custody.json` and `lease-custody.test.ts`

## Broader rerun under host pressure

A combined six-file rerun completed 52 tests successfully. The process was observed stopped by the machine warden while it had only reported the first passing test. Once resumed, the existing independent Python schema-oracle case exceeded its 60-second timeout. The command exited 1, so this is not a full-suite pass. The six lease custody tests passed among the 52. The preceding 47-test combined run was green before the lease change. No remote editor result was produced by either unit-suite run.
