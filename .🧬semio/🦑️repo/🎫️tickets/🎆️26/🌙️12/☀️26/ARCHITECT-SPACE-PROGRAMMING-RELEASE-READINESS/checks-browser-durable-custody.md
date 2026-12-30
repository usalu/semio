# Browser Checks page custody boundary

No safe mountable durable handoff is present in the current owner graph. Scoped check pages are authenticated and pinned under an operation-specific temporary holder in the separate semio-temporary-page-pins-v1 IndexedDB database. The scoped server receives page receipts but no authenticated committed-head receipt or complete archive root roster; operation terminal calls finish, aborting the publication and releasing those pins. A candidate alone is not proof that the committed document references it.

Browser folder save receives a document id and opaque archive bytes, and indexedDbDocumentRecordsV1 atomically commits head plus archive in semio-browser-documents. The head has key, path, document id, format, byte count and timestamp, but no exact archive digest, admitted root roster, or binding to the scoped operation. The two IndexedDB databases cannot share one transaction. Reopen reads only the archive bytes. Its page reader defaults to the HTTP blob-page store; the temporary normalized store exposes only holder-bound reads. The existing typed ArchiveRootVisit and ArchivePlanEmitter can enumerate a sealed source-bound root roster, but this inspection found no mounted browser archive-plan owner linking that roster and an exact saved head to scoped temporary sessions. Snapshot actor known-roots are in-memory and discarded on actor retirement.

A coherent owner change requires:

1. A schema-first save protocol carrying a source-bound, complete, bounded archive root roster and exact document/head identity from the committed snapshot owner; reject untyped or changed sources. The browser document save owner must capture a writer lease and compare the precise prior head and archive identity, not infer authority from a guest-supplied claim.

2. A host-owned, cancellable staged durable holder that transfers only authenticated complete chains from the exact live scoped operation and any previously committed roots. All page and reference writes must settle before the new head is committed. A failed transfer, stale binding, denied commit, cancellation, quota error, or crash must retain the old head and old holders; idempotent retry and bounded abandoned-stage cleanup need explicit ownership.

3. A strict atomic document transaction binding the new head, archive identity and sealed root roster to the promoted holder. Cross-database pin-first ordering needs a durable stage/commit journal and recovery, rather than assuming an atomic transaction spans databases. Only after that commit may old-head and temporary holders be retired.

4. A reopen owner that authenticates the exact stored head and roster, restores page read access against the durable holder, rechecks chain hashes and extents, and refuses missing or mismatched pages. Removal and replacement must release only the exact old head once no live reader owns it.

5. Independent browser tests for real IndexedDB transaction failure, cancellation, concurrent/stale head replacement, crash boundaries, exact operation and source binding, reordered/missing/corrupt pages, deduplication, reopen after actor retirement, and prior-head preservation. Existing normalized page and browser-folder tests are useful building blocks but do not exercise this joined custody.

No source changes or heavy native jobs were made for this audit. This is a boundary assessment, not a persistence implementation or proof that large Checks can reopen.
