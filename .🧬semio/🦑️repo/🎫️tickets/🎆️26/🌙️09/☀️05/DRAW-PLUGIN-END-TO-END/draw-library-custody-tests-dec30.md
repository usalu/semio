# Library custody test migration

The browser library test suite now uses the current custody-owned publication contract: live permits and active generations for writes and blob holders, and the current reserved import and recovery-copy methods. Its in-memory record store is paired with an exclusive in-process lock test port. Atomic publication, collisions, recovery-copy conflicts, image retention, stale writer refusal, rollback, cancellation and closed-channel behavior remain covered. Stale-writer checks call the actual store with a live permit and the retired generation.

The focused light Bun run 20261230T023558316Z-22290-p697lo passed all 36 tests with 134 assertions. The lock and blob ports are test doubles; this is not browser Web Locks, IndexedDB, multi-tab or device validation. The only modified source-tree file was browser-store/🧪️tests/📚️library.test.ts; no production code, other tests, browser or build was changed.
