# Missing Snapshot Import Recovery

Two ordinary native installation attempts repeatedly waited on the published image-drain schema after it existed in the live checkout. The module cut reported the missing import, then asked for another cut without giving the snapshot advance the missing path. The current snapshot advance already checks named paths against the live tree before sharing a recent generation and includes those paths in its selective reconciliation.

The settling loop now names only distinct unresolved targets that are regular canonical files inside the issued live root. It rejects escaping paths and unsafe path spellings. The existing advance still verifies the paths against its manifest, closure and source identity. The normal bounded refusal still covers a missing import that has not arrived live. Cancellation during the wait prevents another capture.

The ticket regression failed against the original reacquisition call. The repaired behavior and existing shared-generation tests passed five tests with 27 assertions under run `20261213T032738237Z-74940-ghk03o`. An independent SQLite check of the neutral four-row fixture agreed on the only eligible target under run `20261213T032738226Z-74941-ow4erk`. Both source files passed `repo limits`. End-to-end timing and the exact behavior under a real shared generation remain to be observed.
