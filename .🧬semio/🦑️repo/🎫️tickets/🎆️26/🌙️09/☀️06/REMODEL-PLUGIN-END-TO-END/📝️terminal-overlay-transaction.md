# Terminal overlay transaction

The ticket transform now sends both rename failures and post-rename verification failures through the same reverse-order restoration of every installed file. If any restore fails, it attempts the remaining restores, raises an aggregate error and retains the staging directory and old-file backups for recovery. Candidate transformations and the three expected output hash constants are unchanged; no pinned or candidate files were written.

`pinned-terminal-transaction-test.mjs` passed using deterministic injected failures for an intermediate rename, verification disagreement, successful application and incomplete rollback; it also renamed three real files in a ticket-generated scratch directory, forced post-rename verification failure and verified every original byte was restored. The scratch directory was removed. This test does not simulate concurrent external edits to the target files or a process crash mid-transaction.
