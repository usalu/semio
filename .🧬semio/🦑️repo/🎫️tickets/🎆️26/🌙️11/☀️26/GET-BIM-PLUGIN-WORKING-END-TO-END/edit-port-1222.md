# Large edits on the document port (host-surfaces, 2026-12-22)

## Verdict

True, but the limit that bites is not `advance_actor_body`.

| Check | Limit | Who passes it |
|---|---|---|
| Canonical batch decoder, `maximumPayloadBytes` (`🧮️backbone/🟦️.ts`, Rust `decode_document_backbone_*`) | 262,144 bytes of diff plus inverse payload, **summed over the whole batch** | every receiver: store worker, hub, guest ingest, log replay |
| Same decoder, per operation | 262,144 | every receiver |
| Guest original-message port (`📤️atomic-actor-send.rs:48`) | 262,144 per message | only apps with an original message encoder (Draw and others) and history replay messages; BIM document edits do not use it |
| Guest queued port (`push_actor_backbone_outbound`, BIM's route) | 1,048,576 per message and pending | BIM |
| Store admission | 258,048 per operation and 983,040 per edit, only for `sync_bounded` variants, counting forward operations only | BIM declares none, so any size is recorded |

Intent in the code is one edit = one batch of up to 1,048,576 bytes, so the summed 262,144 contradicts it.
It looks left over from before the batch limit was raised.

Proof: 200 KiB decodes, 300 KiB and 900 KiB fail with `payload-bytes` in `parseDocumentBackboneTransportMessage`.

## What the user saw

| Path | Effect | Source of the claim |
|---|---|---|
| Document without a verified actor (`handleTsRequest` -> `void handleLocalMsg`) | parse throws, unhandled rejection in the worker, no notice; the edit is in the guest, not in the log, gone on reload | read; now tested and fixed |
| Hub document with a verified actor (`📤️turn-effects` parse) | the whole turn routing fails; on the bound send path `localEffectFailure` stays set, so every later edit is refused until reopen | read only, not tested, unchanged |
| Guest queued port, batch over 1,048,576 | `flush_outbound` has already drained the edit when the send fails; it is never resent | read only |

## Done live (TypeScript)

`👷️worker/♻️artifact-lifecycle`: a batch the port cannot decode is answered with `local.backbone-capacity` or
`local.backbone-malformed` instead of an unhandled rejection. Test `🧪️tests/📏️refused-edit` (1/1). The edit is
still not persisted; the person is told.

## `edit-port-1222.patch` (not applied, Rust not compiled)

- Batch payload total = batch byte limit (1,048,576). Per operation stays 262,144, under its own constant
  `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES`.
- Original-message port and history replay message bounded by one hot message, not by one operation.
- Tests: Rust port at 300 KiB, 983,040, 983,041, the largest body and one byte more
  (`original-outbox/edit-sizes.json`); TypeScript decoder corpus `🧮️backbone/🧪️tests/📏️edit-size` (6/6 on a patched copy).
- The TypeScript codec is **in the patch on purpose**: applied alone, the worker would persist edits that the
  current guest and hub refuse to read back. Apply both sides in the same browser build.

The limit protects something real: it bounds what one receiver allocates for one operation and one batch.
Both bounds remain. No splitting or acknowledgement protocol is needed up to one batch.

## Still open

1. One operation over 262,144 bytes, or one edit over 1,048,576 bytes, is still recorded by the store and then not
   deliverable. All BIM mutations are unbounded. Needs admission at publication that counts forward and inverse
   envelope bytes and refuses with `sync.edit-too-large` before recording, or the atomic group.
2. g1-m10 began the atomic group for larger edits (`🧭️edit-lane`, up to 8 MiB, `COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🧾️hub-atomic-groups.md`).
   Nothing produces parts yet. I did not duplicate it.
3. The verified-actor path's sticky failure.
4. Hub socket, database and two-client delivery of a 900 KiB edit were not tested; the hub judges batches with the same decoder.
5. g1-m18's held 14:56 set (turn drive, module loader, handle scope) does not touch this: it adds guest blob effects.
