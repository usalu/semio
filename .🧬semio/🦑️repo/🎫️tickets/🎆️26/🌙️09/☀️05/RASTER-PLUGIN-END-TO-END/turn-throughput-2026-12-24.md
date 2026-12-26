# Import turn throughput (geometry fork, 2026-12-24, by reading l2n; nothing compiled or measured)

**In `turn-throughput-on-l2n.patch` (clock only):** `drive_step` read the host clock unstrided after every job step and reseeded the `ClockStride` with it. It now takes the end reading from `cx.now_us()` (strided) and no longer reseeds. Cost: the callback watchdog's duration is quantised to the stride's read interval (about 512 µs; a short step may measure 0), and a step far dearer than the calibration can be seen late by up to the stride's answers.

**Doubt on the 18.5 %:** raster-site counts about 2 host calls per poll (0.3 %), which does not fit 18.5 % spent reading the clock. Re-profile before expecting that gain.

**Left for the next freeze, not sound by reading in the time:**
- One visit, many job steps: the loop `drive_typed_operation_worker` advances one lifecycle stage per pump; only about 1 in 17 pumps reaches `job.step`. Stepping the job inside `MountedWorkerJobSession`/`WorkerJobSession` changes receipts, parking and cancellation at every layer.
- Turn budget: every turn spends the same 4,100 items and 255,868 copy bytes after exactly 512 drive steps (stop `carried`). 512 looks like `TYPED_OPERATION_UNITS_PER_TURN` (256) driven twice, not an item or copy budget: the browser lends the whole Source as `retainedPolicy`. Raising items or copy would not move that. Raising the unit cap needs knowing what bounds cancel and input latency across the 79 polls of one turn; not established.
- Progress: one UI refresh per 0.78 s turn is already below 10 a second.
- No law written: the passes law needs the session loop.
