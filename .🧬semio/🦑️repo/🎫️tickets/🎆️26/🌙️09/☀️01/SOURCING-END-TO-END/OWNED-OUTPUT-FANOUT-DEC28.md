# Owned output fanout

A synthetic shared Writable with 12 simultaneous pipe sources emitted listener warnings, with 12 error listeners while active and zero after completion. This was transient pipe fanout rather than retained listeners.

Owned execution now forwards through a shared per-sink listener set. Sources pause on backpressure and resume on drain; sink errors and closure reach active producers, source end or cancellation detaches it, pending writes settle before detachment, and the shared sink is not ended.

The focused light Bun suite passed 3 tests and 10 assertions, covering 12 sources and ordering, backpressure, sink errors, cancellation, listener cleanup and the open sink. No child processes were created by the tests.

A managed Bun smoke invoked the real owned command with one short child. Both output channels arrived and the parent still wrote after that child exited.
