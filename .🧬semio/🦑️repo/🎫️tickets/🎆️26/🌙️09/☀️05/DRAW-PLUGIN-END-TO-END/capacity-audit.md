# Capacity Audit

The repository capacity status reports that the graph-plan grant owned by PID 21512 has a live slice worker, PID 37791, using approximately 2,008 MiB and accumulating approximately 839 CPU seconds. The grant has 99 observations and a 2,071 MiB peak. This is not evidence of a stale reservation, so retain it and the existing queued Draw native check.

The queued Cargo request already has a minimum of one job and 2,744 MiB, with a 2,244 MiB shortfall at the sampled instant. The supported `repo cargo --parallelism` control cannot reduce the request below one job. No lower-memory equivalent check was established. Capacity status also reported disk maintenance in progress with a closure descriptor stamp mismatch; do not interfere with the active maintenance.

Source: `repo capacity status --json` and the `repo cargo` interface.
