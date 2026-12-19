# Snapshot Lease Tests

Both failures are test drift, not product bugs and not caused by lane-readers. No blocker filed.

## lane-in-use `pressure pruning retires only quiet unmounted lanes...`
- Commit 95907161be5b dropped the mount handling from the test (SQLite model without `not mounted`, no `mountPoints`), while `pressure.vectors.json` (`mounted`, `mountAtRoot`) and `snapshotPruneV1` (`mountPoints`, `snapshotHasMountV1`) still carry it. The model therefore selected mounted lanes.
- Fix: model filters `not mounted`, the prune gets `mountPoints` derived from the vectors, the inode-pressure calls pass `mountPoints:()=>[]` (hermetic, no real mount census).

## lease tests
- Commit 95907161be5b hardened `snapshotRequireLeaseV1`: the proof binds the lock directory and the owner/started-at/generation files by inode, ctime, mtime and size. A rewrite in place is a forgery even when the old bytes are restored. Three tests still expected restoring the bytes to revalidate the proof (the code is right).
- Fix: tests assert the proof stays refused after restoring the bytes (two tests); the reentrant test takes the second lease first and then tampers (a tamper before the second take legitimately refuses reentry), and is renamed to say the proofs share one birth and a rewritten file stays refused.
- The "exactly one reclaimer of a dead process lease" race test failed once under heavy machine load (process start later than the 1500 ms hold, so a second racer legitimately won after release); passed in 4 further runs. Not changed.

## Result
lane-in-use 14/14, lease 18/18, lane-readers 6/6.
