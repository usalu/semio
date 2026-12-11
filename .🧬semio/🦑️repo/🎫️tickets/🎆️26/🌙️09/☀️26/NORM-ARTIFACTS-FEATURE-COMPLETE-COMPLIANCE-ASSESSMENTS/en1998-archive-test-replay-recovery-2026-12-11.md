# EN 1998 archive test reconciliation

The 04:21 UTC source and archive sweep ran 579 passing tests and 46 hosted skips across the same 51 input files as the 03:39 UTC sweep, which passed 582 tests. A comparison of the 50 family test inputs against retained repository snapshot generation 465 found exactly three missing EN 1998 tests. They cover silo anchor resistance, rounded rectangular splice evidence and documented effective fibre-reinforced polymer stress. The same snapshot stores the three repaired catalogue action links C98-30, C98-31 and C98-32.

The retained manifest records SHA-256 `99f6573c4d03577e2cecd060f72f6effefd28af7f5aa8615ea68ef628bcbb81e` for the EN 1998 SQLite archive test. The on-disk snapshot bytes matched the manifest. The prior live SHA-256 was `9d75c98babfaf0fb95c82a6be29049ad43d4a52df2f2c38308c5d046a6e244f3`. The two versions differed only by the mutation-parser import and the three appended tests. The guarded write restored exactly those bytes and verified the resulting SHA again.

The focused suite passed all 33 tests and 4,963 assertions in run `20261211T042606174Z-56004-kh6q7v`. The restored cases use the third-party Ajv schema validator and independent SQLite queries as well as the production mutation parser and production archive reader and writer.

[Coordinator replica sample](norm-coordinator-reconnect-2026-12-11.md)
