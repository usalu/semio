# Test Snapshot Closure Assessment

The snapshot door forwards explicitly named argument paths before acquiring a snapshot. `snapshotUsedOfOperationV1` discovers test import and member inputs only after acquisition, against the snapshot, so a journal generation can omit a new imported schema. The same stale generation was reused on an immediate second run.

The existing verdict-reuse closure is not an authoritative pre-acquisition source set. It returns only the named test if its bounded key is ineligible, permits unresolved imports and does not prove arbitrary dynamic file reads. The route test reads its driver with `readFileSync(new URL(...))`, so import-only closure discovery does not establish that input. Its synchronous hashing and member traversal also lack a cancellation port. Moving it before acquisition would not satisfy the requested correctness and cancellation guarantees. No production code was changed.

One explicit `SEMIO_SOURCE_SNAPSHOT_FRESH=1` managed test-file retry was started for the two parser and route tests; the existing live-tree light test passed 16 tests and 96 assertions.

The requested fresh capture completed with digest `0370c4e2db93`, generation 208 via full listing, with zero journal lag and zero pending entries. SHA-256 comparison confirmed that the parser, driver, both tests, schema and fixture in that snapshot all matched the live tree. The managed test execution was interrupted after waiting for capacity (exit 130); it reported its 26 used files unchanged. A local light Bun fallback against this captured snapshot passed both files: 16 tests, 0 failures, 96 assertions in 1.60 seconds. The prior live-tree light test also passed.
