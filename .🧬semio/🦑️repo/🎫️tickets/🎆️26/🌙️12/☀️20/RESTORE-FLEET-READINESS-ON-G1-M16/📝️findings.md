# G1 M16 Readiness

Hostname already semio-g1-m16. Replica g1-m16 is joined, synchronization and daemon are running, and the mesh sidecar is running. Status reported 815 incoming files, unknown outgoing count, 15924 overwritten files retained in .cache/f/lost, and no completed tree verification. Do not rejoin, seed, delete recovery files, or assert convergence without further verification.

Readiness reported an incompatible green adoption after failed promotion, then retried repo-mcp stage 2/6. At 03:48 UTC promoter PID 72952 was queued for a 2048 MB grant, with other active builds occupying memory and a 9011 MB cargo request queued. The host was below its memory floor. Existing readiness source includes promotion-deferred retry handling, but the currently observed previous error lacks a busy status and this handling has not been verified for it. No process was terminated. Blocker g1-m16-404 records the capacity issue.

Remaining: follow promotion and green adoption diagnostics to root cause, confirm readiness and scheduler registration, then run repo ./📜️script.ts install in 👷️worker-status, and verify replica convergence and preserved work.
