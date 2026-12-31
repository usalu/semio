# Draw interaction responsiveness follow-up

The active Canvas2d gesture route uses a single-flight sample lane. While the guest holds a turn, non-path gestures retain only recent samples and path gestures retain their ordered samples in batches. The lane deliberately dispatches queued movement before the cancellation message; existing mounted session tests assert this ordering. Discarding that backlog might reduce cancellation latency but would change the established gesture causality and was not proven safe.

The lane's synchronous drain is recursive when a sender returns no promise; a sufficiently large pre-existing backlog of such sends could exceed the JavaScript stack. This is a source-level hypothesis only: no representative Draw workload, third-party check or failure was established. No production change was made. Existing ticket evidence records a pencil-preview scope improvement, but a fresh-source end-to-end performance measurement remains pending.
