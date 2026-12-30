# Held-source artifact receipts

The release run 20261229T121723812Z-2779-6f621j failed for Canvas runtime assets and browser support because the artifact publisher observed live products-store content relative to the held source snapshot. Source authority stays on the held checkout; machine store receipts and publication leases belong to the issued original machine workspace.

The shared publisher now derives both receipt location and lease directory from the issued caller. Existing alias resolution verifies physical identity, and store receipt path validation and content verification remain unchanged. The separate native-transpile explicit platform receipt producer also needs its issued invocation carried through to resolve its machine workspace; it is outside this focused shared publisher change.

A language-neutral fixture drives a held-snapshot integration that publishes two artifacts. The test reads the receipt with the standard JSON parser, independently calculates the directory SHA-256 using Node's crypto and filesystem libraries, verifies the receipt, then changes a byte and verifies rejection.

Before the fix, the focused test failed with the same “Store content must lie inside the workspace” error. After correcting the receipt root, the second publication exposed snapshot-local lease storage being rejected as an active cache partition. After correcting the lease workspace, repo test-file passed: 1 test, 22 assertions, run 20261229T140025821Z-21974-i1of9s, source snapshot 678330ac4b56.
