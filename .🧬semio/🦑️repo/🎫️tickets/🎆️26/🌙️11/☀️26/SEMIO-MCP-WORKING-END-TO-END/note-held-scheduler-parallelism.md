# Note Held Scheduler Parallelism

The live capacity snapshot for `workspace:components` PID 2290 records a run request with fixed 2,048 MB, 289 MB per job, four preferred jobs, one minimum job, 2,048 MB minimum and a 2,048 MB per-job envelope. The logged full one-job amount, 2,337 MB, is 2,048 + 289 MB. A later sample shows its 640 MB quiet grant marked lent, with prior admission and resumption timestamps; this is a managed yield and reacquisition, not evidence that execution never received a grant.

`buildCapacityAskV1` accepts `--parallel=1` or `SEMIO_BUILD_PARALLEL=1` for a future non-Cargo run and sets its preferred job count to one. The managed policy still calculates its fixed and measured floors independently, so one job does not remove this request's fixed 2,048 MB minimum or make the logged one-job full request smaller than 2,337 MB. A different future estimate is possible but was not established. Cargo's own supported control is `--parallelism`, a separate option and owner.

Normal grant lending is already being used. No supported change to the already admitted command or floor-preserving setting guaranteeing a smaller reservation was established. No process, capacity, source or policy was changed.
