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
