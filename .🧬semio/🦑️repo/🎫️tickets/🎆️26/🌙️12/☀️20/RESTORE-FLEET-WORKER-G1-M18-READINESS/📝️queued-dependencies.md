# Queued Dependencies

Checkpoint generation 3531 contained 26,284 queued rows. Besides the busy-promotion trampoline, the queued paths include four macOS worker-status client sources, eight Windows worker-status files, and four native replica daemon supervision or test files. Consequently, rebuilding and reinstalling worker status or changing replica supervision against this checkout before catch-up could use an inconsistent set of source versions. The current trampoline still has the older digest, and readiness remains on attempt 416 with a native standing.

The replica status reported the same live daemon, a reachable store, no health failures, and 26,284 incoming entries. The queue declined since the preceding observation; do not restart the daemon just to accelerate a live catch-up.
