# 📓️ Native sync client: referenced diff and inverse payloads (2026-12-23)

Why: a finalized reconstruction is about 11 MB in one edit; the hub WAL takes 496 KiB.

State: implemented in the live tree, laws written. **Not compiled, not run**: the three build attempts stopped in half-arrived history edits from another machine (`decode_history_observed`, `parse_decoded_document_spr_observed`), before the native sync crate was reached. Verified only by `rustc -Z parse-crate-root-only` and by reading.

Changes alone (the touched files also carry uncommitted work of others): `🩹️native-payload-references-2026-12-23.patch` in this folder.

## Format (owner a8f1ed801754ebb1d, `replication/…/🔗️causal/🫥️payload-reference`)

Schema `blob-ref/v1:<original>`, payload = 32 B BLAKE3 + u64 LE length, diff and inverse independent; no envelope flag. Blobs over `HTTP HEAD/PUT/GET /spaces/{space}/blobs/{hex}`.

## Behaviour (`🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads`)

- Submit: after actor stamping, `reference_payloads`; unstored blobs are uploaded on the pool's I/O lane, the batch waits in the outbox (originals), later edits queue behind it, then one batch is sent.
- Receive: a `Commands` or transformed-`Ack` frame with references is held, with every later `Commands`, `Ack` and bootstrap frame; blobs are fetched, verified, restored, then the frames are applied in order. The server frontier does not advance while held.
- Echoes of already applied edits are not downloaded. A transformed `Ack` is, although its mutation id is known.
- Cancel: `SetBlobUploadPaused(true)` cancels both directions at the next 64 KiB page; `false` clears the fault and restarts.
- New socket: held frames are dropped (the hub replays them); a running upload survives.
- Fault: one `Conflict` event with `payloadTransferUnreachable`/`Refused`, `payloadBlobAbsent`/`Damaged`; nothing is delivered, the edit is kept.
- Progress: `ArtifactSyncStatus.blob_upload` (now also payload uploads) and the new `blob_download`; `completed`/`total` blobs, `sent_bytes` moved.
- Injectable lane: `HubPayloadTransport` (`UreqPayloadTransport` default), `ArtifactActor::set_payload_transport`.

## Laws (`🔄️sync/🖥️native/🧪️tests/🫥️payload-reference`, `blake3` as third party, neutral fixture row 65537)

- `a_large_batch_is_submitted_after_its_blobs_are_stored` (also pause/resume, later edit does not overtake).
- `referenced_frames_are_applied_in_order_after_their_blobs_are_verified` (absent, damaged, repaired; exactly once).

Run: `sh 🐍️cargo-framework-test.sh …/🔄️sync/🖥️native/📦️packages/🦀️rust semio-os-store-sync-native payload_reference_law` (ticket script, from the repo root).

## Open

- Compile and run after the final cut.
- Progress is read from `status()`; a status event is emitted at start and end of a transfer, not per page.
- TypeScript status mirror (`🎭️artifact-actor`) has no `blobDownload`; no shell localizes the four fault codes yet.
- The `Conflict` message text is English only, as the neighbouring image-blob one.
- Native sync crate: about 4600 lines outside tests against `maxActiveLines = 4000` (already over before this change if all count; not checked with the repo tool).
- `🌉️mcp` tests: four `ArtifactSyncStatus` literals completed (two already lacked `blob_upload`).
