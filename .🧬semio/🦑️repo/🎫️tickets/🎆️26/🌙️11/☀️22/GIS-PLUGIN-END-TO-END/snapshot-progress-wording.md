# Snapshot Progress Wording

`snapshotDueV1` selects digest mode for `repo run`. `snapshotRunV1` passes that mode to snapshot acquisition and prints `snapshotNoticesV1` before continuing inline on the live tree. The old shared successful-capture text incorrectly claimed this command read only the snapshot.

The successful-capture notice now selects separate English and German digest text stating that the command runs on the live tree and later edits can affect it. Root mode retains its existing wording. Capture and execution behavior are unchanged.

The language-neutral JSON cases exercise both modes and languages, checked against an independent SQLite mode selection. The focused test failed on digest mode before the change and passed afterward (1 test, 9 assertions) using the registered Bun tool. No heavy build was run.
