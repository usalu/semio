# CAS deadline test regression

Run `20261210T052328354Z-41749-zpaxfg` exercised the exact original content client by applying the CAS 401 patch in reverse in memory after verifying both full source hashes. The existing registered test failed identically with 256 aborted signals instead of zero. The 401 change is not the cause.

The shared `openDeadline().release()` deliberately unlinks the parent and clears its timer, then aborts its private child signal with `AbortError: The deadline was released.` This prevents Bun fetch retaining completed signals. The old test incorrectly uses an un-aborted child as a proxy for a removed parent listener, contradicting that current contract.

The ticket-only `cas-deadline-test.patch`, bound to pre/post hashes in `cas-deadline-test-witness.json`, corrects only the test: it checks 256 added parent abort listeners and 256 removals with matching listener identity, verifies each private signal has the release reason before the owner aborts, and verifies all reasons remain unchanged afterward. The staged actual content-retry suite plus independent SQLite neutral vector passed 14 tests and 765 assertions in `20261210T052441960Z-49472-amsnj5`. This is a fake-transport regression; it does not operate a remote service. Re-read the shared file before integration. No production or service changes were made.
