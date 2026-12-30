# Linear cooperative retirement seam

The linear engine now exposes credit-driven retirement for a nester and a cancelled warm preparation. Each credit consumes at most one curve point, element, index entry, occupied interval, tree value, pin, warm placement, or pending warm iterator item. The 2D inference layer exposes matching retirement methods for a completed or partial solve and preparation, including nested warm admission. A zero-credit call changes nothing. Once retirement starts these objects must not resume solving.

The engine contract test covers zero credits and one-credit draining of both a live nester and a warm preparation using the existing shared JSON fixture. `repo test-file` was invoked; it remained pending without progress for over 70 seconds and was cancelled, so the new test is unverified.

This is a narrow source seam, not a fully hosted retirement path: the job still drops superseded owners, the generic preparation source remains held until its owner is dropped, strings and empty backing allocations release through the allocator, and no framework retirement grants are charged. Connect the scheduler and source ownership before claiming cancellation is fully cooperative.

## Hosted lifecycle assessment

The active job's shared outbox close protocol quotes only the outbox and marks the job closed without draining its linear fields. Moving superseded solves into a queue and draining during regular ticks would leave that queue to be dropped on cancellation, potentially concentrating more work than before. The preparation source can also retain the final Arc to an edited held plan. A safe hosted integration must provide controlled retirement quotes for strings, vector and map allocations and the source's shared ownership, then include those demands in a job-specific close protocol. The existing row cursor does not supply these quotes. No queue or hosted caller was added.
