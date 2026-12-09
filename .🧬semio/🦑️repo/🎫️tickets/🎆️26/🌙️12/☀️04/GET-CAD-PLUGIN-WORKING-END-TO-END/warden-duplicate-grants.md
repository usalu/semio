# Warden Duplicate Grants

`admitUnadmittedTreeV1` previously submitted a fresh synthetic reservation every time it was called for the same live process. The gate already reads and validates grant heartbeat, boot, process birth and format under its writer lock. Its review callback now refuses a new synthetic booking when a live `unadmitted-run` already has the same PID and process birth, and reports reuse only when that reservation covers the requested amount and the holder still has the same birth. Other operation types and process births are unaffected. A larger request is refused instead of being mistaken for covered capacity or double-booked. No existing ledger records are deleted.

The spawned-holder regression checks a repeated admission, insufficient existing reservation, cleanup after process exit, and a distinct live holder. The first targeted `repo test-file` run passed 4 tests with 41 assertions on snapshot `0a504cbd835e`; the test file changed during that run, so a fresh run was requested. The regression was submitted before the change, but admission delay meant no pre-change failure was observed.

Fresh verification passed: 4 tests and 44 assertions, including distinct concurrent holders, on snapshot `100736ba5eab`; all 314 used files were unchanged on the live tree.
