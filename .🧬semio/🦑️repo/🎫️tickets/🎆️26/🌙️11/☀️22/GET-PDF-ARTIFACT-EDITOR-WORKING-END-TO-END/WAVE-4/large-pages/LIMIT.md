# The 262,144-byte limit per edit: what to do

All statements are from reading the live tree. Nothing was compiled or run.

## Recommendation
1. Now: patch 1 (refuse cleanly) and patch 2 (PDF announces like Note, split into batches). Small, local.
2. Do not raise the number.
3. For pictures, fonts, attachments and heavy pages: references into the content-addressed blob store (note session's design). The atomic route only when connected peers must see such an edit all at once.

## Which limit, and who has it
The message exists only when the store has a backbone and the vocabulary installs `with_original_edit_message`. A search finds it in PDF 1.7, draw, raster, remodel, process3d, puzzle 2d/3d/5d, fem and energy (partly config windows); so this is not a PDF-only rule. `S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `C` = `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal`.

One edit = one batch of all envelopes (forward and inverse): `S/🧵️operation-wire/📤️edit/🧳️custody/🦀️.rs:47`. Other vocabularies are split by `document_backbone_batches` (`S/⚙️engine/🎞️live/…/🟰️convergence-early-exit-and-applied-mutation`) and are limited per operation (`S/⚙️engine/🧳️bundle/🦀️.rs:1091` `refuse_unannounceable_edit`).

## (1) Places that enforce or depend on the number
| Place | What |
| --- | --- |
| `C/🦀️.rs:139,145` | batch and payload constants; `:163,171` decoder defaults; `:320` row limit |
| `C/🛬️retained/🦀️.rs:82` | retained decoder payload maximum |
| `C/🧮️backbone/🟦️.ts:9,17,197` | TypeScript twin |
| `S/🧵️operation-wire/📤️edit/👁️.rs:34`, `📤️edit/🦀️.rs:68`, `🧳️custody/🦀️.rs:47` | field, per operation, whole edit |
| `S/⚙️engine/🧳️bundle/🦀️.rs:1099` | pre-announce refusal |
| `S/⚙️engine/🧱️store-components/…/🗑️store-wire-scratch-owner-and-fold-history:142`, `🎞️live/…/🟰️convergence…:134` | batch splitting |
| `S/🔗️backbone/🦀️.rs:109` | `BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES`; the shell refuses larger inbound messages |
| `S/🔗️backbone/📤️atomic-actor-send.rs:48` | actor send maximum |
| `S/🕰️history/🏁️replay/📬️publication/🦀️.rs:36` | history batch payload |
| `🔌️plugin/🧵️instance/…/📬️typed-operation-unit/🦀️.rs:515` | guard before admission (per operation, forward only) |
| `🛢️db/⚙️engine/🎫️handle/📨️submit-admission-and-state:23` | declared submit bytes, reserved four batches at once |
| `📡️replication/🟦️.ts:197` | host retention 1 MiB, 64 messages |
| `📡️replication/🔗️causal/🔀️transition/🦀️.rs:97` | supersede payload 262,144 |
| `🖋️InkCanvasHost/📦️ink-change-budget/🟦️.ts:8` | ink budget copies the number |
| `S/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority:5` | `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` (own constant, same value; whether an archive with a large edit passes it was not traced) |

Related bounds that a raise also meets: one-item 1 MiB (`S/🎮️one-item/🦀️.rs:15`), canonical edit 16 MiB (`S/🧵️canonical-edit/🦀️.rs:46`, JSON text, several times the binary size), atomic group 2 MiB (`C/🧩️atomic-group.rs:17`), shell held bounds 16 MiB per document and 64 MiB total (`S/👷️worker/⚙️constants:7`), per-operation encoder capacity 1 MiB (`📤️edit/🦀️.rs:68`). IndexedDB itself sets no such number; hub frame limits were not traced. Tests and fixtures that spell the number were not enumerated one by one.

## (2) Cost of an 8 MiB edit
- Turns: the writer copies at most 64 bytes per step (`📦️output:92`) and the message loop runs at most 64 steps per turn (`🧳️bundle/📤️message/🦀️.rs:30`): at most 4 KiB per turn. 8 MiB is at least 2,000 turns for the message, several seconds (estimate). It does stay cooperative.
- Memory: edit (forward and inverse values), one encoded buffer per operation, the batch output (writer capacity 4x), the port copy and the shell copy, canonical JSON for the digest. At least 40 to 60 MiB for 8 MiB of payload (estimate).
- Unmeasured risk: `encode_pack_value(to_value())` of `Vec<u8>` payloads (attachments, fonts). If bytes become a value list, memory is tens of bytes per byte and 8 MiB can pass the 512 MB guest limit. Measure before any raise.
- History (64 MiB total after the next round): about 8 edits of 8 MiB; about 50 deletions of a 1 MB page.

## (3) Can the inverse of page delete reference stored content?
Not today. A mutation's inverse is computed from the base snapshot and must carry what it restores; the removed page exists nowhere afterwards (the opening pack has it only if the page was never edited). With a content-addressed blob store it can: the inverse carries a digest, the blob stays while history names it. Same answer for attachments, fonts and pictures.

## (4) Options
| Option | Gives | Effort | Risk |
| --- | --- | --- | --- |
| c: PDF splits into batches (patch 2) | limit is per operation: replace all, stamps, multi-delete, many-page edits work | two lines | peers see batches arrive one by one; encoding happens in one turn; the shell holds 1 MiB of unacknowledged messages, so roughly 1 MiB per burst (inferred) |
| a: do not announce above the limit, mark "full archive needed" | heavy edits work locally | medium to large | the message is what triggers saving (`published()`, `🗨️dialog-origin/…/📄️document/🟦️.ts:329`) and keeps other tabs in step (worker `admitLocalMutations` posts it to the channel). Skipping it needs a new "document replaced" signal that saves and reloads the other tabs, or edits are lost |
| raise to 8 MiB | 1 MB attachments, fonts, heavy page delete | large: every row above, both languages, db reservations, canonical 16 MiB, one-item 1 MiB | high; memory unmeasured; history holds few such edits |
| atomic route (`../atomic/DESIGN.md`) | all of it, all or nothing for peers and hub | largest (8 steps, four uncompiled base patches, about 50 files) | high |
| blob references | pictures, fonts, attachments, heavy pages, small history | large, shared with the note session | medium |

What other editors of the document consume: undo and redo use the store's own edit log, not the message; redaction likewise. The message feeds saving, other tabs, the hub relay and the "persisted" state.

## Still refused after patches 1 and 2
Any single operation above about 255 KiB including its inverse: attachment or font or picture above roughly 120 to 250 KiB, delete or duplicate or replace of a page with about 120 to 250 KiB of program. Refused with the existing notice `mutation.too-large` (English and German), document unchanged.
