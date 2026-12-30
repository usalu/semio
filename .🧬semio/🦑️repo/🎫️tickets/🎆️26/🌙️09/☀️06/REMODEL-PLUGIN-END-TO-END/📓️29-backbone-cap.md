# 📏️ A large edit trapped the actor: the hot decoder applied the genesis cap (29 December)

## Cause
R's `decode_backbone_message_exact` refused every message above `BACKBONE_GENESIS_MESSAGE_MAXIMUM_BYTES` (4 MiB). `decode_hot_backbone_message_exact`, meant to allow one edit batch (64 MiB), goes through it. A 60-photo run publishes a mutation batch above 4 MiB, so the send was refused and the actor trapped. L and the browser's TypeScript already distinguished the two caps.
By reading code, why it depends on import, reload, run: the batch is only checked when a backbone channel is bound and a batch of that size is sent or received; which edits are unsent at that moment depends on the history of the session. This was not reproduced here.

## Fix
- R: the 4 MiB cap applies to genesis messages only; every other message up to the hot cap decodes (`backbone_message_admitted`).
- P and L shell: a document whose backbone failed is reported to the shell (`browserDocumentFailureV1`), which shows the existing failed state with Retry and Download backup instead of an opening that never ends.
- The earlier save is not touched: a save is only written after a published batch was accepted.

## Law
`🏪️store/🔗️backbone/🧪️save-open-caps/` (R, P): genesis, hot message, edit, channel, saved document and opening-command caps, with admitted and refused sizes; Rust law and Bun twin. L has no copy: its decoder was already right and has other names.

## Checked
- `cargo test -p semio-os-store-backbone -- save_open_caps` in R: compiled, 2 passed.
- Bun: law twin 1/1 (R, P); `browser-documents` 11/11 (P); Bun syntax build of the three changed P shell files.
- Not run: a browser run of the failing sequence; a test of the new failed state; typecheck. L is not compiled.
