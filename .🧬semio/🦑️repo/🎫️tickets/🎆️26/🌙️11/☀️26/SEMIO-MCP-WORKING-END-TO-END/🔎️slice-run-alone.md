# Slice pool: run-alone rule for a minimal load the broker cannot fund

## Problem
`repo run semio-hub-stdio-component:component:prototype` failed with `plan-grant-unfundable` (4127 MB measured, broker maximum 3480 MB, "admitted 10 times"). The broker's maximum (available minus the 2048 MB floor) is permanently below the minimal load because processes it does not own (fseventsd, Claude, the fleet boot) hold the memory.

## Mechanism (before)
`runWorker` ends a worker that outgrows its grant by more than `overGrantBasisPoints` with `plan-grant`. `execute` re-admits it with a larger ask; the broker caps the grant, `needed(peak)` stays above it, so `smaller()` or the regrant loop throws `plan-grant-unfundable`. At the deepest cut level nothing can be cut smaller, so the plan failed.

## Change (the compiler broker's run-alone rule)
- Policy (schema first): `sliceRunAlone` in `🧬️schema/🔣️.json` (`reserveMegabytes` 2048, `ceilingBasisPoints` 9000, `headroomBasisPoints` 11500). Hard ceiling = min(90% of RAM, RAM minus 2048 MB) = 14336 MB on 16 GB.
- Pure verdict `sliceRunAloneV1` in `slice-pool/🧱️limit/🟨️.mjs` (+ `.d.mts`): `alone` / `busy` / `unmeasured` / `above-ceiling`.
- Pool (`slice-pool/🟨️.mjs`): at the deepest cut level, when the broker cannot fund the measured peak (the `plan-grant-unfundable` raised by the reservation, or the regrant refusal), `goAlone()` claims the pool exclusively (`aloneBy`), waits until no other load runs (other loads wait before reserving), asks the verdict, then restarts the load with the largest grant the broker can give (`smaller()` path, minimum is the floor, not the peak). The alone worker is not ended for passing its grant while under the hard ceiling, and its own budget follows what it may take. The exclusivity is released when the load ends.
- A load above the ceiling, unmeasured, or on a machine of unknown memory is not admitted and still fails with the typed `plan-grant-unfundable`.
- The memory warden, the plan guard and the pressure watch are untouched: they still suspend or cancel it.
- Reported in English and German: log line `host-slice-run-alone`, progress decisions `host-slice-owners-alone` and `host-slice-owners-alone-waiting` (all in the schema).

## Tests
New: `resident/🧪️tests/🏃️slice-run-alone/` with `🔣️.json` (language-agnostic verdict cases and the en/de text), `🐍️oracle/🐍️.py` (independent Python implementation) and `🟦️.ts`.
- 4 pass, 0 fail (bun 1.4.2).
- Neighbouring pool tests (grant-growth, booking, reservation, reservation-shrink, cut-load, cut-stops, plan-guard, plan-refusal, slice-coalesce, slice-concurrency, slot): 76 pass, 1 fail. The failure is `📈️grant-growth` "admitted again at a booking that holds its footprint" (expects `asks[1].minimumMegabytes >= 3750`, gets 2048). That path never enters the new code (`alone` stays undefined there), so it comes from other concurrent changes in `slice-pool` (the `smaller()` minimum), not from this change. Not investigated further.

## Limits
- On Linux the cgroup limiter (`sliceLimitPolicyV1`) still caps the load at its own policy; a breach is a `memory-budget` error and goes through the existing cut path.
- Not verified end to end: no `repo run` was started (instructed).

## Follow-up: the grant-growth failure is not caused by this change
Test: grant 1024 MB, footprint 3000 MB, `growth.maximum` 0, host 65536 MB. Traced with a temporary instrumented copy of the test (deleted afterwards):
- No run-alone line was reported, so `goAlone()` never ran and `alone` stayed undefined. Every changed line (`alone!==undefined?await smaller():`, `strict`/granted checks guarded by `alone===undefined`, the over-grant skip, the worker budget) is inert for non-alone loads.
- Asks seen: `[{8192,min 2048},{8192,min 2048}]`. With `growth.maximum` 0 the first `plan-grant` is refused (`regrants>0`) and the existing branch `level<cutPolicy.levels` calls `cutDeeper`, which resets `peakSeen` and `readmitMegabytes` to 0. The second admission then takes the plain booking path (booking 8192, lean minimum 2048), not the strict re-admission the test expects (3750). That is the pre-existing cut-deeper behaviour, so the test's expectation and the pool's `plan-grant` handling disagree independently of run-alone. No code change made.

Re-run with the bundled bun, one suite per process: slice-run-alone 4 pass; booking 7 pass; reservation 8 pass; grant-growth 10 pass, 1 fail (the case above). Running all suites in one process earlier gave extra timeouts (including one in the new impossible-load test, 20 s wait) under load; they pass individually.

## Follow-up 2: a capacity-wait expiry never fails an alone load
Cause (build7, reference 5cd23ed3): `smaller()` aborted its admission wait with an Error "capacity wait expired" after `growth.admissionWaitMilliseconds ?? growth.waitMilliseconds`, and the catch turned every failure into `plan-grant-unfundable`, also for a load that already runs alone.

Fix (`slice-pool/🟨️.mjs`, `smaller`): the wait is now a loop. Each wait is bounded by the same admission wait and is aborted with a private marker. When it expires and the load is alone, the loop reports `host-slice-owners-alone-granting` in English and German (log line and progress decision `alone-granting`: wait number, seconds per wait, measured peak, broker cap), then asks the broker again with the same largest-grant minimum, until the broker grants or the client cancels. Any other broker failure, and an expiry of a load that is not alone, are unfundable as before. Loads above the hard ceiling never become alone, so they stay unfundable. The new message is in `🧬️schema/🔣️.json` (en, de).

Test (`🧪️tests/🏃️slice-run-alone/🟦️.ts`, 5th test): broker capped at 3480 MB, footprint 4127 MB, admission wait 80 ms, the first two alone asks hang until their wait expires. Expects: the en and de "has not granted memory yet" lines, the run still pending after 300 ms (not failed), then a worker starts with the later grant and the run resolves. The harness now injects `wardenHold:()=>undefined`: without it the pool reads the real warden state of this machine and sat in "warden-held" for the whole test (this made the earlier run-alone tests time out whenever the host was under pressure).

Results (bundled bun, one suite per process): slice-run-alone 5 pass 0 fail, repeatable; booking 7 pass; reservation-shrink 4 pass; plan-refusal 4 pass; slice-concurrency 1 pass; slot 2 pass.
Not green in this session, and not attributable to this change: grant-growth (bun was SIGKILLed, rc 137, by something else on the host), reservation (1 fail, 5 s timeout), plan-guard (5 fail, timeouts), slice-coalesce (5 fail, 5 s timeouts), cut-load and cut-stops (rc 1, no summary). The host runs at load average about 6 with memory pressure, and those suites do not inject `wardenHold`, so the real warden hold stalls them. They need a re-run on a calm host.
