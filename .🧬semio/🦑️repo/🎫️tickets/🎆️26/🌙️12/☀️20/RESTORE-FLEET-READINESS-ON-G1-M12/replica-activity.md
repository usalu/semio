# Replica Activity

At 2026-12-20 16:29 UTC the worker view reported 189 queued checkout paths and `replica-catching-up`. The mesh service log reported 41 changes applied with zero dropped at 16:29:25, followed by a 15-second loop turn. This proves an apply batch completed, not that the whole backlog is draining faster than incoming changes. The readiness sidecar log reported event-loop stalls of 8 to 37 seconds around this period.

The dry-run collection request `11aea1380e95` still read `requested` after its client timeout. The cancelled daemon Cargo check produced no verification verdict.
