# Hub Operation Wait Tests

A native authority unit test drives the shared language-neutral fixture through FakeControl and the real OperationContext. Six cases and fifteen steps cover waiting without renewal, actual checkpoint renewal, exclusive deadline, cancellation precedence over stall and deadline, and a backwards clock after a checkpoint.

The isolated ticket harness extracted the current checkpoint, check_wait and check_bound_at methods verbatim, compiled them with pinned Rust against a minimal control, and passed all six cases. An independent Python/SQLite window-query oracle passed all fifteen fixture steps. The full workspace unit suite and actual guest timeout scheduling were not run. Generated source and binary were removed; scripts and fixtures remain for reproduction.
