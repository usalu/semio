# Browser page retention

The existing IndexedDB `BrowserBlobStore.hold` grants the destination holder to a set of already stored addresses in one strict read/write transaction. Its previous implementation retained all cloned blob values in JavaScript during preflight and could commit after cancellation from its final synchronous progress callback. A maximum-sized paged reference can contain thousands of roughly 64 KiB records.

The store retains unique addresses, record sizes and missing addresses, plus the final fetched record so a single-address hold does not reread its payload. It processes each payload separately during the same transaction, with cancellation before writing and after the final progress notification. This keeps the JavaScript payload footprint bounded by two records while preserving all-or-nothing behavior, input deduplication, exact progress, retry on quota and the existing retained and cached record format. The extra reads are intentional to preserve complete missing-address reports and byte progress without retaining the payloads.

The neutral `holdBatch` fixture exercises mixed pinned/cached records, duplicate input, ordered missing results, first and last progress cancellation, successful retention and reopening. Independent SQLite commits/rollbacks supply expected holder state. The original implementation failed at the final progress event in `20261227T015050797Z-28269-uzcs90`. The current blob-store and collection suites pass 22 tests and 147 assertions in `20261227T015144068Z-30083-7rufus`. The Chromium test using actual browser IndexedDB is queued as `20261227T015221770Z-31258-em9kha`.

The snapshot read catalogue now validates against the canonical paged-reference implementation, takes a detached copy of exact metadata, rejects contradictory or malformed receipts before admitting any new root, and counts only distinct digests against its bounded capacity. The neutral receipt fixture checks the canonical reference shape using Ajv. The original catalogue failed all three contract regressions (`20261227T015411923Z-35360-whqw19`). The catalogue and generic guest-blob suites passed 6 tests with 29 assertions (`20261227T015424469Z-35947-ofhoz8`).

These changes provide the transactional hold and actor-local catalogue prerequisites. They do not establish which pages an archive owns, authorize a check command to publish pages, pin those pages under a durable document commit, or make them portable across archive export, synchronization and native reopen. The editor's large-result commands still need those end-to-end integrations.


The combined final source suite, including the immutable check-result manifest decoder, passed 33 tests and 1,295 assertions in `20261227T015650854Z-41852-o6uhl2`. TypeScript syntax checks and the tracked diff whitespace check exited zero in `20261227T015948959Z-48582-fuo52m` and `20261227T015948957Z-48584-vkii9p`.

## Exact page ownership

Local document reads now check and authenticate the requested hash inside the exact held-page read transaction. A cache entry or another holder's pin grants no read. SQLite and the IndexedDB test double reproduce cache-only, foreign, shared and released cases. Run `20261227T023626920Z-40613-373mt6` reproduced the pre-fix read, and `20261227T023653411Z-41819-1hhv9z` passed 27 tests and 189 assertions.

Original-image promotion acquires every hash from the exact operation staging holder before attaching permanent custody. An absent staging membership leaves any previous permanent batch in place. The independent SQLite and browser fixtures passed 37 tests and 195 assertions in `20261227T023903460Z-47722-ls9mtk` following the failing run `20261227T023841537Z-46680-skq1lk`. Browser page effects still need to publish through the operation-scoped holder and archive receipt.

Pinned page publication and holder promotion now listen to cancellation until their IndexedDB transaction settles. A cancellation queued by the final progress notification aborts both operations while the previous stage pins remain intact. SQLite independently rolls back the proposed holder. The prior source failed in `20261227T030936638Z-53545-a1pkbk` and the combined browser durability suite passed in `20261227T030958904Z-54386-gznnys`.
