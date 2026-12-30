# Selected attachment integration

PDF attachment requests retain the exact record ID and all 32 bytes of the canonical revision. The existing u64 is the first eight revision bytes in big-endian order for the established resource lane. The reactor validates the complete revision on admission and before publishing the immutable output. The no-selection wire frame appends tag 0, and a selected attachment uses tag 1 with its UTF-8 ID and fixed revision bytes. Checkpoint and attachment selection are mutually exclusive.

Selected completion uses a typed binary descriptor in the existing status frame. The descriptor carries the ID, full revision and filename. The status retains the MIME type and raw byte count. Browser delivery checks both handle authority and all descriptor identity bytes. It can cancel the held output without draining remaining bytes. Individual borrowed strings and the descriptor copy advance within paid native turns.

The PDF producer and browser mailbox are staged. The browser worker can cross the existing command ingress on the authenticated child without exposing a general raw command endpoint to the effect. Each poll, chunk or cancellation must refer to a handle issued by that child. One status reply is expected for its action sequence. The selected attachment and ordinary Save clients use different result shapes within the same lifecycle.

Independent request checks passed five accepted frames, eight invalid inputs, seven malformed frames and six SQLite exact-authority cases. Detached TypeScript sink, mailbox and segmentation checks passed. The version pin, browser actor worker tests, native compilation, and real paid-retirement and Chromium receipts are pending. The staged code is outside the installed proof build.

- [Request schema](selected-media-submit.schema.json)
- [Request wire vectors](selected-media-submit-vectors.json)
- [Rust reactor stage](selected-media-reactor-anchors.mjs)
- [Rust status stage](selected-media-result-anchors.mjs)
- [PDF export job staging](PDF-ATTACHMENT-JOB-REGISTRATION-STAGING.md)
- [Browser staging evidence](SELECTED-MEDIA-TS-STAGED-EVIDENCE.md)
- [Effect boundary evidence](SELECTED-MEDIA-EFFECT-EVIDENCE.md)
