# Package Original Route Handoff

## Existing production routes

`🌎️hub/🏗️bootstrap/🪞️pair-blobs/📨️routes/🦀️.rs` owns `put_blob`, `get_blob`, and `head_blob`. Their `authorized_for_blob` guard resolves the session and enforces the declared space-level blob policy; it intentionally denies a document share access to the space content store. Upload receives a complete `Bytes`, verifies the supplied BLAKE3 address, copies into DB I/O pages, and writes `state.db.storage().await.payload()`. Download reads that same payload store and materializes an HTTP body. These routes neither check a Layout ImageLink nor pin a document revision, operation or generation. A space-level bearer and a caller-supplied digest are therefore insufficient evidence for an original Package member.

The same route module has `get_active_checkpoint_pair`: its `DocumentScope` guard is rechecked before and during data production. `authorized_for_canonical_pair` delegates to document-read authorization, which supports an exact document share; it is a useful access-check precedent, not a link or revision authorization. Its response is accumulated into a `Vec`, and its operation owns checkpoint-pair data rather than image originals. `get_document_status` exposes frontier values but does not bind link membership to an immutable snapshot.

## Storage identity constraint

`HubBlobStore` bounded staging and verified bounded reads belong to `HubInstance` through the server product `InstanceStores` (`🌎️hub/🗄️stores/🦀️.rs`); the Hub state separately carries `instance: ServerState<HubInstance>` and `db`. The existing HTTP blob routes use the latter DB payload port, not the former bounded store. An upload receipt in one must not be assumed readable from the other. The implementation must choose and connect one production byte owner end to end, or explicitly introduce a verified bounded transfer with retirement and tests. Merely invoking `begin_bounded_write` does not connect it to the currently mounted HTTP blob endpoints.

## Highest priority next implementation

Start at a real Layout image capture operation and extend the blob-custody schema and host mapping to carry its retained source capability, actor/session, document, link, expected revision, operation and generation. Drive bounded ingestion into one actual durable CAS owner; publish only after verifying the BLAKE3 and length. Commit the receipt to that exact link using the Store revision guard. Deny or settle cancellation and stale authority before publication. Then expose a revalidated operation-bound original source from that same store to `ExportOwners`, preserving the source identity across both Package passes. The host needs a bounded asynchronous page/reloan protocol or a deliberately admitted bounded retained source; the existing synchronous loan alone cannot await the host. Exercise the mounted path with real bytes, a Store-issued revision and a separate ZIP/SHA-256 oracle, including stale revision, wrong link, missing blob and cancellation.

No production code or tests were changed in this investigation: neither of the existing routes supplies the complete ownership boundary, and a synthetic provider or an unmounted helper would not make an authentic Package original.
