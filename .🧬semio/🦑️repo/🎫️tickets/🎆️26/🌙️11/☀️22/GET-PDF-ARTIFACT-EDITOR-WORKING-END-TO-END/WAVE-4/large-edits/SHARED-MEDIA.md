# Picked pictures when the store keeps no original message

Patch `shared-media-publication-without-original-message.patch` (base: live `typed-operation-unit`, mtime 25 Dec 01:19; oversize v2 and 1b do not touch this file). Law: `pdf-large-picture-law.patch`. Both apply and parse; nothing is compiled or run.

Change: one branch. The media lane is taken only when the publication is a picker's **and** the store's operation wire has `original_message_admission`; otherwise the ordinary batched lane publishes the same pages. Stores that keep the message run the identical code as before (the only move is the unchanged refusal in front of the branch).

## The media lane against the ordinary lane

Both end in `admit_apply_batch_for_purpose` (`🖱️store-cursor-operations/🦀️.rs:278`); the media lane only passes `media_app`.

| What the media lane did | Ordinary lane |
| --- | --- |
| Staged pages: `ArtifactStoreBatchSourceOf … with_paged_inputs(pages.take())` | the same line: moved once, only after every admission check. Refused or unfunded: they stay in `emit` and are retired with it. Admitted: the publication owns them and its close retires them. Cancel in the middle is the publication's ordinary close. No second owner, so nothing is freed twice |
| Byte accounting: batch birth plus the transaction text | batch birth; no transaction text |
| Refused empty pages | a picker with no mutation never reaches the branch (`has_artifact_mutations`), before as after; the store refuses zero items |
| Refused extra mutations, a transaction, a stream | the same refusal, now before the branch, for both lanes |
| Refused an actor other than the store's local actor | **not repeated**: authored by the captured actor, as every command |
| Required a causal issuer (`original_message_admission`) | not needed: operations are announced by `flush_published_apply_batch` → `document_backbone_batches` |
| Minted a transaction `{app}#original-media` | **none**. History: one batched publication is one edit, so one undo and one redo (law). The hub refused rows with that tool outside atomic admission, so none is an improvement there |
| One message for the whole edit | split into batches of at most 256 KiB. A peer receives them one after another, not atomically, as for every other large edit with large-pages patch 2 |
| Verb on the edit | passed on, unchanged |

Per-operation size check before anything is applied: the existing guard above the branch iterates `artifact_mutation_iter`, which chains the pages (`📨️emission/🦀️.rs:499`), so it covers both lanes.

## Law

`registered_pdf_large_picked_pictures_are_one_undo_step`: a 3 MiB JPEG (fixture picture padded with comment segments) and a 100 KiB PNG (padded with a text chunk) picked from disk; accepted, placed, one undo removes, one redo restores. It runs the configuration of the tree it is built in: with the message before large-pages patch 2, without it after. Run it on both. Raster, remodel and process3d have no new law; their path is textually the old one.

Open: a 3 MiB picture announces about 3 MiB at once; it needs large-pages patch 4 for the local burst (not checked together).
