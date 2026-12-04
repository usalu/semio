# Viewer Cancellation History

The reproduced cancellation test expected command history to remain empty after a successful Copy. The framework records a completed typed operation with no document lane as a command, so the first stale-generation refusal correctly leaves Copy running and its successful settlement adds a Copy history row. The snapshot itself was unchanged.

The cancellation law now checks unchanged document content, requires newly recorded rows to be non-edit Copy commands, and expects exactly one command row after the stale cancellation and successful Copy. Existing fixture cases continue to check stale refusal, accepted cancellation without clipboard publication, and a subsequent successful Copy. Coordinated native validation remains pending.
