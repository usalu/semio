# Draft acknowledgement preserves exact writer custody

The current durable writer admits acknowledgements only for locally retained or explicitly adopted drafts. It keeps a separate in-memory identity for each queued write, records the committed IndexedDB sequence and rechecks the exact sequence, writer, edit and document scope before deletion. An acknowledgement received before adoption cannot remove the draft after adoption. An acknowledgement received while its own write is being inserted still settles that same write. Reusing the same operation ID cannot cancel or redirect an earlier queued cleanup.

The writer releases an attachment pin only after deleting the matching pinned row. Failed cleanup keeps the same removal pending after row deletion. The selected removal retries both a storage exception and a retained count when storage cannot yet release all pins.

- The pre-change run `20261230T191846685Z-23171-ygzraw` showed that a current acknowledgement removed both an active predecessor draft and an independently adopted draft whose acknowledgement had arrived before adoption.
- The retained-pin quota case went red separately in `20261230T192113883Z-29979-68gue7`. The current predecessor/current writer and deferred-worker suites passed 13 tests and 93 assertions in `20261230T192141398Z-30988-080ffm`.
- The current outbox suite passed 19 tests and 57 assertions in `20261230T192141397Z-30989-6a898b`. The related worker/actor batch passed 85 tests and the isolated library-entry custody test passed one. The live publisher source matched app channel 29 in `20261230T192141397Z-30990-4knvu6`.

The row receipt captures current source ownership. The installed predecessor can still issue its own late scope-and-ID removal after closing, and both generations still use the same persistent holder name for the same edit ID. An across-process pin cleanup journal and dedicated per-generation pin namespace are not part of this change. The independent database test is not a Pages candidate or real old/new browser receipt.
