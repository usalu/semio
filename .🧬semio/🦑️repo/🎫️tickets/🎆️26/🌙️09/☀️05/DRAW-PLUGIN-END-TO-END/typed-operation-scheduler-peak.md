# Typed Operation Scheduler Peak

The typed operation formerly called `checkoutTestPlatformV1(host, origin, pin)` without a gate or peak. That helper only emits `semio-peak-mb` when a gate is supplied, so scheduler placement saw peak zero despite the worker using `remoteBudgetV1` (the larger of catalogue and request memory, clamped to policy). The client now emits the existing offload peak property with that same effective budget. Scheduler placement and the worker admission receive a coherent declared size; there is no scheduler wire schema change or reduced budget.

The language-neutral `fleet-ranking.json` placement vectors and an independent Ajv conditional schema oracle cover a 3072 MiB action with 3035 MiB free, a matching memory-class cooldown, a higher cooldown threshold, scheduler commitments, and sufficient headroom. The test captures the actual action platform sent to `ship`, parses its peak through the scheduler parser, and passes it to `placementHasHeadroomV1`. It also checks a request below its catalogue budget. Before the fix the focused regression failed: expected 3072, received 0. Afterwards the typed operation and ranking suites passed: 23 tests, 382 assertions.

The published fleet `freeMegabytes` is host-ledger spare above a floor, not the physical `os.freemem()` checked by the operation worker, and the scheduler subtracts commitments not published in the fleet row. A size-specific client ranking based on that value would therefore be inexact; class cooldowns previously did not apply to the zero-peak scheduler action. Ranking and the four-peer cap remain unchanged, so this fix does not establish that the previously observed Draw fallback would choose a different peer. No live operation or heavy build was run.

Files changed:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts`
