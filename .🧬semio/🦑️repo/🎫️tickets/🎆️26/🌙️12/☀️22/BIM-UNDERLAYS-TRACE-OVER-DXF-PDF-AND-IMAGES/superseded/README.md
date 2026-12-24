# Set aside, do not apply (2026-12-23)
Written before the 64 MiB edit landed at 06:17. `4-edit-parts` records one import as several edits with one undo; it is no longer needed.
`5-sync-waiting-parts` conflicts with the landing in 7 files. Findings in it that the owners of the large-edit route may want to check in their version:
- a long backlog was replayed after a reconnect as one message, which fails above the message limit;
- the queues before the port is bound held 1 MiB, and the shell dropped the excess without a notice;
- for a document saved in a folder, the outbox was not emptied after saving;
- when the hub refuses a batch, waiting batches that depend on it must be dropped as well;
- more than 2,000 pending operations are refused; in a browser actor one refused part blocks later edits until the document is reopened.
All of this was read or tested against the live tree of 06:03, not against the landing.

`0-edit-size-frozen-1223` (import in parts for the sealed state) was dropped after review round 23: a crash between parts, redo after a cancel and an own edit in between leave half imports. One import is one edit instead.
