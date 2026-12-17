# Same-Boot State Remount

The persistent State child volume can receive a different device number after a same-boot remount while retaining its original backing, receipt, and data directory inode. Previously the original-child remount proof was issued only across boots, so the data binding refused this valid remount.

A committed original State allocation now receives the same private remount proof on either boot path. Receipt hash and backing device, inode and size, authenticated parent-child custody, mounted witness and current root checks remain required. The stored data binding is unchanged and the original data directory inode remains required. Cross-boot uncommitted allocations still refuse admission.

Validation: the focused remount suite passed 5 tests and 45 assertions. Shared cases use an independent SQLite oracle and cover same-boot valid remount, substituted backing, receipt changes, foreign parent, and the admission rules. The real Draw launch is being verified separately.
