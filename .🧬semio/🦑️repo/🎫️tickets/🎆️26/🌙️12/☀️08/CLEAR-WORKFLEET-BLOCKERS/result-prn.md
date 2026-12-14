# PRN: Lease Registry Prune Test Failures

## Done
- Root cause of the 4 failures (they already failed at git HEAD): the test rows of dead processes had no `startMs`. `processRecordAliveV1(pid, undefined)` maps that to `startMs 0`, and `processHolderAliveV1` returns alive for `startMs === 0` ("a missing creation time cannot release the holder"). So `readLeaseRegistryEntriesV1` never saw pid 2147483646 as dead, and the folders and rows stayed. It is not a sandbox pid issue, and DOC's guess was wrong. The product is correct: the registry itself always writes `startMs` (flush), and a record without one must stay conservatively live.
- Fix in the test only (`leases/order/tests/prune`): `row()` now writes `startMs` (the real creation time for the live own-pid row, `1` for dead rows). The nonexistent pid 2147483646 is then dead by `processPidExistsV1`, deterministically (above every OS pid maximum), with no seam needed. No assertion weakened.
- DOC's violation-retention code and its test are untouched and green.

## Verified by
- `repo test-file` leases/order/tests/prune: 8 pass, 0 fail (before: 4 pass, 4 fail).

## Not done
- No product change, so no INSTALL REQUEST.
