# Scheduler admission ingress

Live native-build admission added a scheduler executable detachment call after Cargo completion, but its scheduler module had not yet exported the function. Frozen repo-3 lacked the call. During this investigation the concurrent owner added the export and hardlink fixture tests, so no production source was edited here.

The detachment implementation rejects nonregular or symbolic paths, leaves singly linked files unchanged and copies multiply linked output to a private same-directory staged file. It preserves permissions, verifies the original identity, size and timestamps, checks the staged file and atomically replaces the admitted executable; the old Cargo alias remains on its original inode. The existing receipt refuses nonunique files, so the subsequent proof and receipt still refer to the private actual executable.

The live `repo tools exec --light node` ingress returned `ingress ok`. The scheduler receipt and detachment suite passed 13 tests and 61 assertions. No Cargo build or process signal was started. Frozen R7 was not touched.
