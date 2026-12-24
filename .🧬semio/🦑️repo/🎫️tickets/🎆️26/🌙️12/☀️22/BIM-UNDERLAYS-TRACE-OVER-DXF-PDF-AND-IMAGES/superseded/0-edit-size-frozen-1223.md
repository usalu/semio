# Patch 0: one file import of up to about 6.5 MiB in the sealed builds (2026-12-23)

`0-edit-size-frozen-1223.patch`, for the sealed state `~/.frz/underlay2-base` only. Apply it before patches 1 to 3. It is **not** for the live tree and disappears when the builds use the live framework. The Rust has not been compiled, and its tests have not been run.

## Choice: parts (B), not one large edit (A)
- The hub writes one batch as one log transaction, and that must fit one readable segment of 496 KiB (`🛢️db/📝️wal/🦀️.rs`, `preflight_submit`; `DB_IO_MAX_READ_BYTES`). No constant raises this safely.
- Live therefore keeps the log small by uploading large payloads and logging references. That needs a wire form, an upload state in the worker and native actor, hub admission, restore at Check In and receivers that wait.
- Parts of at most 256 KiB pass every stage as it is. One import is about 35 edits, one undo and one redo.

## What the importer must do
Its `NaturalFileStream` needs `fn in_parts(&self) -> bool { true }`. Without it the import is one edit and is refused above 960 KiB. One operation may encode to at most 258,048 bytes. Patch 0 does not contain this line.

## Limits
| Stage | Before | After |
| --- | --- | --- |
| One edit, not in parts | 983,040 | same |
| One part of an import | none | 260,096, headers included |
| Backbone batch / its payloads | 1 MiB / 262,144 | same |
| Guest queue | 1 MiB, 64 messages | same; the next part waits until it is empty |
| Unacknowledged edits: worker, native and wasm actors, port, queues before the port | 1 MiB, 64 | 8 MiB, 128 |
| Batch the worker sends | 512 KiB | 256 KiB |
| Batch a Rust actor sends | whole outbox | 256 KiB, one edit never cut |
| Replay to the guest after a reload | one message | messages of 256 KiB |
| Hub batch, log segment 496 KiB | | same, no hub file changed |
| Command into a guest | 8 MiB | 16 MiB, the size of the largest document archive |
| Edit result, original media | 8 MiB | same (now stated separately) |
| Document archive, cold pair | 16 MiB | same |

The 512 KiB batch of the worker was already wrong in the sealed state: the hub refuses payloads above 262,144 together, for good. The 8 MiB command let a document of 8 to 16 MiB be saved in a folder that then did not open again.

## What replaces it in live
| Here | Live |
| --- | --- |
| parts, group undo (`🎮️one-item`, `✏️edit`, `📒️store-log-operations`, `📬️typed-operation-unit`, `📥️natural-file`) | one edit up to `EDIT_MAXIMUM_BYTES`, 64 MiB (`📡️replication/🆔️ids`) |
| backlog of 8 MiB, 256 KiB batches (`👷️worker`, `🔄️sync`) | `🫥️payload-transfer`, `🫥️payload-reference`, `🫥️actor-payloads`, hub `🏗️bootstrap/🫥️referenced-payload` |
| command of 16 MiB | **nothing: live still has 8 MiB for a command and 80 MiB for an archive.** Its owner should check the reload of a folder document above 8 MiB |

Documents written with patch 0 stay readable: a part is an ordinary edit whose transaction id ends in `/0`, `/1` and so on. In live one undo takes back one part, not the import.

## Other patches of the parent ticket
`edit-result-1222`, `edit-port-1222` and `storage-gate-1223` apply before and after this one. `view-copy-1223` is already in the sealed state. `bounded-edits-1222` and both `sync-backlog-1222*` do not apply to the sealed base even without this patch. `edit-port-1222` is not needed.

## Test it
1. `~/.frz/underlay-parts0/overlay.py --fresh` makes private copies (`run/base`, `run/patched`); `test.sh base|patched bun|vitest [file]` and `bun-tests.sh base|patched` run in them; `patch.py` rebuilds and checks the patch.
2. TypeScript, new: `👷️worker/📮️hub-outbox/🧪️tests/🚦️backlog/🟦️.ts`.
3. Rust, written, first to run: `✂️edit-parts` (one-item), `🧺️whole-edit-laws`, `🫴️file-action-laws`, `🧪️transaction-ref`, `📮️mailbox-and-backbone-envelope-laws`, `♻️rebootstrap-…-laws`, `🔬️document-socket-connect`, the command-ingress unit tests.
4. Browser, with a DXF of about 6 MiB stored: import, one undo, one redo, reload. Repeat never saved, in a folder, on the hub, and offline then online with a reload while offline. Cancel once in the middle: nothing may remain.

There is no new text a person reads.

## Known limits
- An import of 6.5 MiB takes about 13 MiB of the 16 MiB archive (state and history). Undo followed by a second large import can pass 16 MiB; the document then no longer saves. This is the same for one large edit.
- The native desktop reads a folder document only up to 8 MiB (`🚪️lifetime/📥️folder-load.rs`); not changed.
- If the hub refuses one part, the others stay until undo. More than 2,000 pending operations are refused.
- The harness of the outbox tests imported a second, unused binding table, so waiting for storage did nothing; corrected in the harness only.
