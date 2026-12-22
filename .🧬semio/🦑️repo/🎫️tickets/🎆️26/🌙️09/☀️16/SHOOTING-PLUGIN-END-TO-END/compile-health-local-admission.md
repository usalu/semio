# Compile health yields to the local admission queue

The opportunistic health sweep had a local Cargo child waiting while interactive WGPU and Forms requests waited in the host gate. Fleet idle-slot availability suppressed health's local busy result. The host gate records the interactive requests as `interactive` and the sweep Cargo child as `batch`.

The health gate checks the existing host pressure witness, then reads the validated live host waiters without reclaiming their records. An interactive waiter is sufficient to stop opportunistic health. The local scheduler separately checks queued and running non-background work, excluding jobs owned only by the exact `compile-health` agent. Remote free slots no longer suppress local demand. Existing fleet placement still decides each round's ownership; a manually demanded round still uses the explicit demand path.

The existing cancellation watcher retires the sweep's owned child after the configured consecutive busy polls. The interrupted job is reported as yielded and remains in the count of work left. Its previous diagnostics and coverage are retained. The change did not stop or restart any live process.

The focused Bun tests passed 26 rules and 219 assertions. The neutral host-pressure fixtures use an independent SQLite oracle. The round law checks cancellation, retry status, retained diagnostics, and unchanged coverage. A read-only live health gate sample reported local contention.
