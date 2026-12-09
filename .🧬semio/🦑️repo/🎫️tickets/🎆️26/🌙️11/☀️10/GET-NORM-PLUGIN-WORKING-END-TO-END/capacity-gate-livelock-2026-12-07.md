# Capacity Gate Livelock 2026-12-07

## Cause
`policy::competing_ownership` was a blanket boolean checked in `attempt()` before any decision. Any quiet, lent, holder, handover or non-fixed rebuild grant, or any upgrade, grow, rebuild, holder, inherit or lent waiter, returned `Wait::Loan` for every non-graph waiter, whether or not memory was free. Dead-owner grants were never filtered, so their rows and `.attached` and `.upgrade` markers kept competing.

## Change (Rust, `host-capacity/🎫️gate/🚪️selection`)
- `🦀️.rs::attempt`: the blanket early return is removed. Rows whose owner is gone are dropped via `policy::without_vanished`. Vanished grants are retired and their stray markers swept in the same pass, under the writer lock.
- `policy.rs::pick`: the unloaned physical evaluation (`decision::evaluate_unloaned`), previously applied only to Interactive priority, now runs whenever Interactive holds grants or `competing_ownership` is true. A waiter is admitted when the request fits physically with no loans applied, i.e. even after the competing grants reclaim what they lent or hold quietly. Otherwise it waits on `Wait::Loan`.
- `policy.rs::without_vanished`: new pure function that filters dead-owner grants and waiters.
- There is no TS twin of the gate predicate. TS only has `decideHostCapacityV1`, whose behaviour is unchanged.

## Tests (language-agnostic corpus in `🚪️selection/🧪️tests/`)
- `decisions.json` gains `heldExtra`, merged into the held grant, with three cases: quiet grant plus a fitting waiter is admitted; lent grant plus a fitting waiter is admitted; quiet grant plus a waiter that fits only by reclaiming a loan waits on Loan.
- `vanished.json` is new: a dead owner's upgrade waiter and quiet grant are ignored and reclaimed; a living owner's upgrade waiter still competes. It is driven by `vanished_owners_leave_no_competing_ownership` in `🧪️tests/🦀️.rs`.

## Verification status
NOT RUN. The cargo test, `repo capacity run --memory=2048 --cpu=2 -- repo cargo ... test -p semio-framework-capacity-run-admission`, waited about 30 minutes on "Waiting for released memory." under the installed native gate, which has this very livelock. I cancelled my own run (pid 3172). The tests need to be run once the fixed native binary is promoted, or after the host's quiet and upgrade grants clear. Compilation has also not been checked.

## Needed
Promotion of the native repo binary is required and is left to the other agent. The case with `loanOnly` in `decisions.json` is an unverified expectation that the unloaned evaluation refuses it. Adjust the fixture if the first run disagrees.
