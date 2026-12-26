# ⚙️ Many job steps per visit: design (geometry, 2026-12-24, by reading l2n)

## What the other 16 of 17 drive steps do
A mounted job step is a round trip: **submit** to the process pool → **run** (on wasm only when somebody pumps; the pool has no threads and `pump` runs one job) → **consume** the outcome → **acknowledge** → **resume** → submit again. Each arrow is one lifecycle step of `drive_worker_step`.
`drive_typed_operation_worker` loops those steps but pumps **once, after the loop**. After a submit the next lifecycle step finds nothing, makes no progress, the loop breaks, the pool is pumped, and the outcome waits for the next visit (which first walks every layer again: publication cursor, receipts, grants). So the other steps are: ~4 bookkeeping steps of the round trip, one empty "not yet" step per visit, and the publication ladder around them.

## Change
Pump **inside** the loop. After each lifecycle step, if the pool has queued work, pump it; the loop ends only when a step made no progress **and** nothing was pumped, or on the unchanged bounds: turn items spent, `cx.should_yield()`, the worker wall (4 ms scaled, below the 8 ms bound), 256 iterations, a parked read, a fault, a change between preparation and close.

## Unchanged
Each step is the same `drive_worker_step` under the same loan; receipts are summed into the one receipt already. Parking (`original_read_parked`) is asked before every iteration. Cancel is read before every iteration (`cx.is_cancelled()`), input is answered between turns as before (the visit is no longer than its wall). Native targets have pool threads and behave as before.

## Not covered
Progress publication and result publication are untouched. The pool is shared: a visit may run another operation's queued job (that is what `pump` does already). One job run can exceed the wall; its own slice budget bounds it.
Unverified: nothing compiled or measured; the gain depends on the job's own step size.
