# Remote Execution Idle Grants (2026-12-06)

## Symptom
`repo capacity status` showed the remote-execution service (one bun process) holding 8+ grants, each "idle ... 150-372 MB reserved but only 0 MB observed for 1100-1500s, so N MB are charged": about 1.8 GB charged for nothing while cargo builds queued.

## Findings
- Acquisition: `remote-execution/🛰️agent/🟦️.ts` `reserve` takes one `tryHoldHostCapacityV1` grant (`operation: "remote-execution"`, lent, `retainReservation: true`) per task, and the worker (`👷️worker/🟦️.ts`) releases it when `run()` ends (finally block) - per action, not per connection or slot. Release on completion, error and cancellation is correct.
- The grant is taken when the task is received. The worker meter (`task-memory`) only attaches the action process at spawn, so while a task stages inputs, waits for blobs or the checkout-test begin, `observedMegabytes()` is 0 for as long as that takes (up to the task timeout).
- The ledger already has an idle decay (`idleHostMegabytesV1`), which is what printed "idle". But it charged `min(reserved, max(keepMegabytes=512, 2 x observed))`. For a reservation of 150-372 MB the keep floor of 512 MB exceeds the reservation, so the "decayed" charge equalled the full reservation: idle grants never decayed at all. Eight such grants = 1.8 GB.

## Root cause
The idle decay floor (`keepMegabytes`) was applied even when the tree holds nothing, so any grant reserving less than the floor was charged in full forever.

## Fix
A retained grant (`retainReservation`, as the agent's grants are; ramping non-retained grants keep their 512 MB floor as before) whose tree holds 0 MB for the idle window books nothing and is charged 0 MB (it regrows within one heartbeat when the tree grows, via the existing release hysteresis). Applied in all three implementations of the pure function:
- `host-capacity/📏️decision/🟦️.ts` `idleHostMegabytesV1`
- `host-capacity/📏️decision/💳️charge/🦀️.rs` `idle`
- `host-capacity/🧪️tests/💤️idle-grant/🐍️oracle/🐍️.py`

Regression: two cases added to `host-capacity/🧪️tests/💤️idle-grant/🔣️.json` (retained 300 MB remote-execution grant holding 0 MB for 30 min is charged 0; the same grant low for only 5 min is not idle yet), checked by the TS test and the independent Python oracle.

## Not changed
Moving the grant acquisition to the spawn of the action process (so staging holds nothing) would be a larger change of the worker admission order; the decay now bounds the cost of staging to 0 MB after the idle window.

## Verification
- `repo test-file` on `host-capacity/🧪️tests/💤️idle-grant/🟦️.ts`: 8 pass, 0 fail (TS result equals hand-written fixture and the Python oracle; lane and report cases unchanged).
- Rust port edited (`charge/🦀️.rs`) but its cargo tests were not run here.
- `repo capacity status` at the end showed no remote-execution grants: pid 8921 was already gone before this work began, so the leaked grants had already been freed. The remaining remote-execution bun processes belong to other sessions/fleet, so the service was not restarted. The fix takes effect for a service started from now on.
