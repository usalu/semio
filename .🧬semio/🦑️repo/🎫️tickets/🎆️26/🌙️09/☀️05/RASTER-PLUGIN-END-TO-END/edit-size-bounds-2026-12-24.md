# 📏️ Byte bounds on the way of one edit (geometry, 2026-12-24, by reading `/private/tmp/l2n`; nothing compiled)

"24" and "48" mean one edit whose encoded bytes are 24 / 48 MiB. Paths under `🧰️framework/`; `OS/` = `🛍️products/💻️os/🔨️modules/`.

| Stage | File | Number | 24 | 48 |
|---|---|---|---|---|
| store admits one edit | `OS/🏪️store/🎮️one-item/🦀️.rs` | 67,108,864 − 65,536 | yes | yes |
| guest → backbone, actor wire writer | `OS/🏪️store/🔗️backbone/📤️atomic-actor-send.rs` | 64 MiB incl. 10-byte prefix | yes | yes |
| guest outbound / inbound queue | `🔨️modules/📡️replication/🔗️causal/🦀️.rs:881` | 128 MiB, 64 messages | yes | yes (two fit) |
| **Rust hot message decoder** | `OS/🏪️store/🔗️backbone/🦀️.rs:117` | **was 4 MiB** (genesis cap applied to every message) | **was no**, fixed by `actor-wire-bounds-on-l2n.patch` | same |
| genesis message (initial pack) | same file :111 | 4 MiB | no, if an imported pair travels as genesis (by design refused on the hot path) | no |
| page / store worker reads the message | `🔨️modules/🛰️backbone/🔀️message/🟦️.ts` | 64 MiB, generic varint | yes | yes |
| local batch decoder (TS) | `…/🔗️causal/🧮️backbone/🟦️.ts` | 64 MiB per batch and payload | yes | yes |
| worker → IndexedDB, archive write | `OS/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts:37` | 80 MiB **for the whole archive (all history)** | yes, up to 3 such edits | one; a second makes every later save fail |
| reload / cold pair | `…/🧊️cold-pair/🟦️.ts`, `📡️spr/🧵️channel/📦️archive` | 80 MiB, 1,024 members | as above | as above |
| archive export / import (portable) | `…/📦️archive/📦️portable/🟦️.ts` | 80 MiB | as above | as above |
| member envelope on load | `…/📦️codec/🧬️owned-schema/…:5` | 256 KiB per member | not used by raster's photo import | same |
| native folder reopen | `OS/🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs:13` | archive and pack 8 MiB, spr 4 MiB | no (native only; no TS caller found) | no |
| native hub outbox | `OS/🏪️store/🔄️sync/📤️hub-outbox/🦀️.rs:50` | 32 MiB | yes | no (native with hub) |
| one command page → guest; request answers | `📡️replication/📡️wire/🎮️command/📥️ingress`, `⏱️trace/🧮️memory` | 8 MiB | edits are not sent as one command | same |

## Law
`🔗️backbone/📤️original-outbox/edit-sizes.json` still described the old 1 MiB message cap (it would fail now). Rows are now 300 KiB, 2 MiB − 1, 2 MiB, 16 MiB, 48 MiB, 64 MiB − 10, and two refusals; the Rust test also decodes each accepted wire with `decode_hot_backbone_message_exact`. Not run.

## Not checked
Pack decoder limits inside `BackboneMessage::decode_op`; the file-import transfer page → guest; hub side; browser storage quota.
