# Large content: proof

2026-12-22. Re-read after the fleet sync of the same day. **Nothing was compiled and neither test file was run**; behaviour is from source reading. The TS
bounds were checked with a plain `node` script against the real encoder and decoders.

Bounds now: one operation 262,144; ordinary batch 1,048,576 (was 262,144); atomic batch 2,097,152. A new refusal, `sync.edit-too-large`, exists for
variants declared `sync_bounded` (258,048 per operation, 983,040 per edit). **Draw declares none**, so nothing below shows it. Owner: ticket
`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END`.

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `C` = `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal`, `D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `🌎️hub/🏗️bootstrap/🔌️document-socket`, `W` = `M/🏪️store/👷️worker`.

## Failures and open points

1. **The atomic lane cannot carry one large row.** Atomic decoding raises the batch bound to 2 MiB but keeps 262,144 bytes per row (`C/🦀️.rs:331`, `C/🧮️backbone/🟦️.ts:197`). One 1024×768 image is one row of at least 4.7 MB. No grouping, flag or chunking of rows admits it; the image must leave the mutation (blob reference), or the per-row bound must change. This corrects `🧾️hub-atomic-groups.md`, which treats generalised atomic groups as covering large ordinary edits: they cover many small rows only.
2. **The picker route fails for large images even on a local document.** It passes `outbound = true` unconditionally (`M/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs:277`, line not re-checked), so the 262,144 row bound applies whether or not a backbone exists.
3. **A paste that fits is still not all-or-none for the second user.** The hub outbox sends at most 16 envelopes and 524,288 bytes per batch, one batch per ack (`W/📮️hub-outbox/🟦️.ts:80`, `flushMutationsToHubIfReady`).
4. The real byte size of a 1,000-layer paste is not known: only Rust encodes Draw operations. The Rust test prints it.
5. Unchecked: whether a turn that emits atomic parts in `app-command` mode trips `action-publication-unprojected`. `W/🧷️actor-reservation/📤️turn-effects/🟦️.ts:155` counts envelopes of ordinary batches only.
6. `D/🚪️io/🖼️image/🧬️blob/🦀️.rs` writes `blob: None` into `DrawingImageAsset`, which has no such field (`D/🧬️schema/🦀️.rs:447`). No `#[path]` mount was found under `D`, so it looks like an unmounted draft.

## Tests (unrun)

Folder: `D/✏️editor/💾️store-preparation/🧪️tests/🔬️large-content/`

| File | What it drives | Expected today |
|---|---|---|
| `🔣️.json` | shared numbers | |
| `🟦️.ts` (`bun test`) | the real TS batch encoder, `encodeBackboneMessage`, ordinary and atomic decoders, `parseDocumentBackboneTransportMessage` | green: it pins the bounds (the paste filler is now 1,024 bytes so that it still exceeds the ordinary batch) |
| `🦀️.rs` | real `DrawingMutation` codec, `drawing_history_wire`, `ArtifactOriginalEditMessage` | the image test red; the paste test unknown (red only if the real edit exceeds 1,048,576); the size test green |

Mounting (not done, existing Rust and Cargo files are frozen): in `D/✏️editor/💾️store-preparation/🦀️.rs`

`#[cfg(test)] #[path="🧪️tests/🔬️large-content/🦀️.rs"] mod large_content_tests;`

and in its `Cargo.toml` dev-dependencies `semio-framework-value = { workspace = true, features = ["testkit"] }` (needed unless already unified).

**Rust-only:** the Draw operation bytes (`dsl::variants_binary::encode_op`) and the precommit message writer. TS never encodes a Draw operation; the TS test uses zero-filled payloads of a stated length, so it proves admission bounds and nothing about Draw's codec.

**Hub versus folder:** the producer is the same code for both, so the Rust test runs one path. They differ only after worker admission: folder persists, hub relays. A full `handleLocalMsg` run with each binding is not covered.

## Byte arithmetic

A sample `[u8;4]` is a tuple of unsigned integers, written as packed varints (`🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🦀️.rs:117-118,147-148`): tag 1 + count 1 + four zigzag varints of 1 byte (value < 64) or 2.

| Quantity | Bytes |
|---|---|
| Per pixel | 6 to 10; the fixture pixel (120,130,140,255) is 10 |
| 1024×768 = 786,432 pixels | 4,718,592 to 7,864,320, plus headers |
| Ordinary batch bound | 1,048,576 (4× to 7× exceeded) |
| Atomic batch bound | 2,097,152 (2× to 4× exceeded) |
| Per row bound, both lanes | 262,144 |
| Largest square image in one row | about 161×161 (10 B/px) to 209×209 (6 B/px) |
| 1,000-row paste | fits 1,048,576 if the mean envelope is at most about 1,048 bytes, ids, schemas, forward and inverse included |

## (a) Placing a 1024×768 image: what happens today

Original picker (Add layer → Image). The same for hub and folder documents.

| Step | Where | Result |
|---|---|---|
| Picker request | `D/✏️editor/🧾️bounded-commands/🦀️.rs`, `picker_step` (~175-195) | file dialog opens |
| Admit publication | `M/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:495-512` | `for_gesture_iter` passes (Draw bounds no variant); transaction tool `{app}#original-media` |
| Encode operation | `M/🏪️store/🧵️operation-wire/📤️edit/🦀️.rs:66` (`admit_paged(…, 262144, 1<<20)`) | exceeds the row's output bound |
| Refusal | `M/🏪️store/🧵️operation-wire/📦️output/🦀️.rs:41-50` | `OwnershipLimit`, "operation output payload extent exhausted", as `VcsError::InverseRefused` (`M/🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs:15`) |
| Fault code | `M/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs:166` | `member.publication` |
| Author sees | `settledFaultNoticeV1` (`🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`), Draw declares no notice | "The operation was refused (member.publication): operation output payload extent exhausted" (German: "Der Vorgang wurde abgelehnt (…)"). The last hop, typed-operation fault to this notice, is inferred |
| Local document | the message is built before the Store publication | unchanged; neither asset nor layer |
| Second user | nothing left the actor | nothing |

Image drop or replace takes the ordinary route: the same refusal at the same place.

## (b) Pasting 1,000 layers: what happens today

| Step | Where | Result |
|---|---|---|
| Clipboard job | `D/✏️editor/📋️clipboard/🦀️.rs:11` `MAX_NODES = 1024`; job emits one `createLayer` per layer | admitted (clipboard text must also fit 1 MiB; not measured) |
| Admit publication | `…/📬️typed-operation-unit/🦀️.rs:495` | passes: `createLayer` is not `sync_bounded` |
| Encode edit | `M/🏪️store/🧵️operation-wire/📤️edit/🧳️custody/🦀️.rs:47` passes 1,048,576 as the whole-edit bound | each row fits |
| Result | | **no longer refused** unless the mean row exceeds about 1,048 bytes; then the whole paste faults as in (a). On a hub document it leaves in envelope batches of at most 16, so the second user can see half of it |

The Rust test settles the real size.

## (4) Picker image refused on a hub document "at any size"

**Confirmed by reading, with one qualification:** two different failures. Above the row bound the edit fails locally, as in (a), and never reaches the hub. Below it the hub refuses it.

Below the bound:

| Step | Where | Result |
|---|---|---|
| Actor writes an ordinary envelope batch, although the rows carry the media tool | `📤️edit/🦀️.rs`, `🧳️custody/🦀️.rs`: no caller of `AtomicBackboneSender::edit_prefix` outside the hub relay (`C/🏪️atomic-hub.rs:124`) | no `[0x80,0,'G',0]` tag |
| Worker treats it as ordinary | `W/♻️artifact-lifecycle/🟦️.ts:169-185` | folder: persisted, works. Hub: queued as `Commands` |
| Hub | `H/🧱️types/🦀️.rs:128` → `M/🛢️db/🗿️artifact/🧬️contract/🏷️ids-command-and-messages/🦀️.rs:54` | `Ack Rejected`, reason "invalid argument: original media rows require authenticated atomic admission", no messages |
| Author | `W/🧮️hub-ack/🟦️.ts:18,60`; `commandRejectionNoticeV1` | code `hub.refused`, notice "Change refused by the hub" (`sync.command.rejected`); the edit and queued dependents are retracted |
| Second user | the hub relays nothing | nothing |

**Root cause:** the producer half of the atomic lane was never written. `CommandBatch::new` is right to refuse.

**Not fixable in TypeScript alone:** the hub also closes client parts with 4401 while `ATOMIC_SOCKET_PERSISTENCE_ENABLED = false` (`H/🦀️.rs:39,787`). Wrapping rows in the worker would be a second producer and would still hit that. No TypeScript was changed.

**Fix per file** (restores images up to the row bound only):

| File | Change |
|---|---|
| `M/🏪️store/🧵️operation-wire/📤️edit/🦀️.rs` | When the rows' transaction tool satisfies `is_atomic_backbone_tool`, write `AtomicBackboneSender::edit_prefix(&edit.id, …)` before the batch, in its own offset-tracked phase (the prefix is up to 262 bytes, `pending` holds 64) |
| `…/📤️edit/🧳️custody/🦀️.rs` | For such edits pass `ATOMIC_BACKBONE_MAXIMUM_BYTES` (and 4× capacity) instead of the 1,048,576 batch bound |
| `…/📤️edit/👁️.rs`, `admit_paged` arguments | Unchanged: the row bound stays |
| `M/🏪️store/⚙️engine/…/📑️delegating-operations-and-publication/🦀️.rs` | None: `advance_bound_document_outbound` already splits a prepared message into parts, and the plugin app calls it |
| `H/🦀️.rs` | Remove the flag and both dead branches, after the conditions in `🧾️hub-atomic-groups.md` (resend after lost ack, limits) |
| `W/🧷️actor-reservation/📤️turn-effects/🟦️.ts` | Check point 5 above |
| Tests | Extend `🦀️.rs` here with a small picker image expecting a prepared message; add the two-socket hub test |

For photo-sized images, additionally publish a content-addressed reference instead of samples (design: `🖼️large-content.md`).
