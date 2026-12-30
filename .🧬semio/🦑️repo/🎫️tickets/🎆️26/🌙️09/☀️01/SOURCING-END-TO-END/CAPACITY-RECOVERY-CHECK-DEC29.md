# Capacity recovery check

At the 15:34 UTC sample, run record `20261229T153237307Z-63322-8l89hh` was running with PID 63322. Capacity status showed its ticket session with zero grants and one waiter: PID 63333 requests at least 512 MB; available headroom was 345 MB, 167 MB short, with host pressure `warn`. That snapshot had no idle grants or capacity deadlocks. Lease status showed no waiters or ticket-matching holders. Scheduler status separately reported no running or queued scheduler jobs; its queue is not the capacity queue. Estimated grant-end timing is a prediction, not proof of release.

No exact stale ticket-owned resource was identified for safe normal reaping. The other sampled grants belonged to interactive services or other work, outside this audit. No process, lease, cache, shared service or queue was changed. Capacity and ownership can change after the sample.
