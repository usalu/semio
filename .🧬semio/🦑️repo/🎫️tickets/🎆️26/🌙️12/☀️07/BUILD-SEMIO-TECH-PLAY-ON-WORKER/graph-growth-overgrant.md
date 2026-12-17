# Graph growth stall and over-grant

## Evidence

Release attempt `a2f500c6f69949d2ac79dcd390b6f240` (lines 210-212): the slice held 3413 MB, used 3977 MB, asked for 6553 MB (minimum 1559 MB), the gate reported 1421 MB free above the 3276 MB floor, and two seconds later granted 6420 MB. 3413 + 1421 = 4834 MB. The 16 GiB host then froze.

## Root cause of the over-grant

`decideHostCapacityV1` lends a graph plan (a request with a minimum) two balances on top of the free room: `lendable` (the unrealized balance of other ramping grants that do not retain their reservation) and `ownLent` (the unrealized balance of graph-plan grants of the plan's own process). Both are reservations that will still be realized as resident memory. The plan request carries `queuedSinceMs` from its first queueing, so `waited` always exceeded the bypass bound and the loan applied at once. The slice therefore received free room plus memory other grants had booked, which exceeds what the gate itself reports as available to the request. The decision that must not lend (`evaluatePaidGraphHostCapacityV1`, mirrored by `evaluate_paid_graph` in Rust) existed and was tested but the gate never used it.

## Root cause of the stall (earlier finding)

* `grow()` in the slice pool stopped (SIGSTOP) the worker for every growth request, even when the worker was within its grant, and again while parked for the denial cooldown. A denied request cost up to 90 s wait plus 120 s cooldown, up to six times.
* After a wait deadline the denial only set a cooldown; an over-grant worker was parked and re-asked instead of leaving the load through the existing checkpoint, reap and retry path.
* The worker state was `unknown (no process data)` because the host knew the worker pid only from a slice report, which a stopped worker never sends, and a pending growth request without gate facts was not classified as waiting.

## Changes

* `host-capacity/📏️decision/🟦️.ts`: `settleGraphPlanDecisionV1` keeps a graph plan admission no larger than the plain paid decision (or the paid wait).
* `host-capacity/🎫️gate/🟦️.ts`: graph-plan requests settle their decision with the paid evaluation.
* `slice-pool/🟨️.mjs`: growth pauses the worker only when it is above its grant; a deadline denial of an over-grant worker ends the load with `plan-grant-unfundable` (cut smaller, run alone or refuse); later over-grant after an unfunded ask ends the load the same way; the warning-pressure guard compares the footprint with the smaller of grant and plan limit; the progress detail carries `workerPid`.
* `service/host/🟨️.mjs` and `worker-state/🟨️.mjs`: the worker pid from progress feeds the probe; a reservation without a grant is `waiting`.
* Tests: `parked-worker` (cases and exact over-grant numbers), `worker-state` vector, `growth-overgrant` fixture with the measured numbers.

The Rust decision library keeps `evaluate_paid_graph`; the gate-level settle helper is TypeScript only and needs a Rust twin when the Rust gate is wired.

## Review and serial runs (2026-12-15)

Review: `settleGraphPlanDecisionV1` and Rust `settle_graph_plan_decision` are the same three-line rule (the Rust twin and its fixture test exist, so the note above that the Rust helper is missing is outdated); `upgrade` applies it to graph-plan requests, and no compatibility layer remains. The `growth-overgrant` fixture is shared by the TS and Rust tests.

Verified runs:

* PASS `host-capacity/tests/growth-overgrant`: run `20261215T151757818Z-94134-ojne62` (9 pass).
* FAIL `resident/tests/parked-worker` before the fix: run `20261215T151812148Z-94494-kl1lys` (the two warning-reap tests received `plan-grant-unfundable`). Root cause: the slice pool built `createOverBudgetWarnWatchV1({now})` without `seconds` and `reserveBasisPoints`, so the watch could never trip. Fixed with `memoryPressure.warnOverSeconds` (5) and `warnOverReserveBasisPoints` (20000) in the resident schema and policy type, read by the pool. Not yet re-run.
* Repairs after the power cycle (replica restored older files): added `scriptProcessWaitStateRecordV1Of` to the wait-state module and the TS twin `hostBackingPressureMegabytesV1` plus `pressureCharge.backingBasisPoints` in `admissionHostV1` (the Rust and tests already had them).
* NOT RUN, host blocked: runs `20261215T184043804Z-5668-lhj9rd` and `20261215T184058800Z-5719-7ghea5` exit 75: `Installed package changed since capture: typescript/package.json (typescript@5.9.3 -> 1.0.0)`, and the live tree cannot be promoted (`cas/volume/gate/🟦️.ts:7:73 schema.definitions.Gate.const is not defined by the schema`, another agent's in-flight work). worker-state, cancel, grant-growth, grant-livelock, slice-run-alone and warn-over are pending until the installed typescript package is restored and the tree promotes.
