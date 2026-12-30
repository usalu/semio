# 🧩️ Large authored edits travel as one atomic group (design, 2026-12-25)

Read only; nothing compiled, run or edited. Lines are of the live tree before the note session's landing.

`C` = `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal`, `S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `H` = `🌎️hub/🏗️bootstrap/🔌️document-socket`.

## 0. Premise correction (read this first)

Pictures do **not** travel as a group in the live tree.

- No production code writes the carrier prefix `0x80 0 'G' 0`. `edit_prefix` is called only by the hub relay (`C/🏪️atomic-hub.rs:127`); the only other producer is a test. So `AtomicBackboneSender` never runs for a real edit.
- `ATOMIC_SOCKET_PERSISTENCE_ENABLED = false` (`H/🦀️.rs:39`): the hub closes `4401` on the first part.
- `../../ATOMIC-ADMISSION/` holds four unlanded, never compiled patches that close exactly these gaps (hub admission and scope rule; browser worker order, custody, offline, `local.hub-outdated`; Rust sync relay; guest prefix and port carrier bound). They are keyed on the tool name and capped at 2 MiB, 256 KiB per row.

**Proposal:** this work is stacked on those four patches, rebased onto the post-landing copy, and supersedes their tool rule and limits. Writing a second admission beside them would duplicate about 50 files. If the coordinator rejects this, their content has to be redone inside this patch.

## 1. Route rule and format

One rule, no tool name, no size special case per editor:

> A publication travels grouped when its canonical batch does not fit `batchBytes` (256 KiB), or when the publication itself needs one history edit for several rows (paged picked file). Otherwise it travels as today.

| Concern | Today | New |
| --- | --- | --- |
| Neutral mark | tool ends `#original-media` | the carrier itself: prepared message `0x80 0 'G' 0, edit id, rows`; parts `0x80 0 'G' 1`; hub lane `[0,8]`/`[0,16]` |
| Durable mark | WAL `SAE1` descriptor, but fanout and replay sniff the tool | the descriptor only; `Option<AtomicWalEdit>` travels with the committed frame to `encode_document_fanout`, hello tail, check-in |
| Sealed rows | all need one equal transaction (`C/🦀️.rs:253`, `🏪️atomic-hub.rs:111`, TS `:114`) | equal `Option<transaction>`, document, actor, verb, line; unique ids; no history transition |
| `is_atomic_backbone_tool`, `ATOMIC_BACKBONE_TOOL` routing | hub `types:82`, DB `ids:53`, engine `:124`, check-in | deleted |

The envelope encoding does not change. `original-media` stays only as the picture transaction's name, if wanted.

Schema first: new `C/🧬️schema/🧩️atomic-group/🔣️.json` with `batchBytes` 262144, `partBytes` 65536, `groupBytes` 8388608, `hubInflightBytes` 67108864. Rust and TS constants are tested against it. `groupBytes` bounds the prepared message (prefix, edit id, all rows) and is checked by the author's Store whether or not a hub or any backbone exists.

## 2. Limits that must follow the group total

| Place | Change |
| --- | --- |
| Row limit inside the group, `C/🦀️.rs:320`, `🧮️backbone/🟦️.ts:197` | use the remaining `limits.maximum_payload_bytes`; the ordinary decoder passes 256 KiB, the group decoder `groupBytes` |
| Guest writer `S/🧵️operation-wire/📤️edit/👁️.rs:34` (field), `🧳️custody:47` (writer, `4×`), `🦀️.rs` (`admit_paged(262144, 1<<20)`) | `groupBytes`; prefix written when the running length passes `batchBytes` (length known after encoding: prefix is emitted by a first sizing pass over the field lengths, no re-encode) |
| Note session's guard (bundle, `flush_outbound`, supersede pump) | same constant, same declared code and EN/DE text. History transitions and supersede replacements stay at 256 KiB (`SUPERSEDE_PAYLOAD_MAX_BYTES`) |
| Receiver `[Option<CausalPayload>; PARTS]` (`atomic-group.rs:220`) | paged list reserved part by part; 128 inline slots would raise `birth_demand` copy bytes past a 4 KiB grant and never start |
| Port and worker queues (1 MiB, 64) | ordinary bounds unchanged; carriers counted apart, see 3 |
| Checkpoint replay record extent | `groupBytes` |

## 3. Senders and queues

- **One sender.** `flush_outbound` (`S/⚙️engine/🎞️live/…/🛰️history-lane-commands-and-outbound:305`) no longer sends an oversize batch itself: it builds the prepared message, appends it to `original_outbox`, and the existing `AtomicBackboneDelivery` drains it. While the outbox is non-empty every later batch is appended behind it, so nothing overtakes. It must get `(edit id, rows)` from `announce_operations`, not a flat envelope list.
- **Full outbox or queue:** the message stays owned by the outbox or by `pending_report`; a failed send keeps the frame (`send_ready` sets `sent` only on success). Never drop; `flush_outbound` today calls `take_outbound` before sending and loses the batches after the first failure: take per batch after acceptance.
- **Parts are contiguous:** the outbox front is one group until acknowledged; the worker and native relay assemble the whole group before putting it, as one unit, at its place in the ordinary outbox (ATOMIC-ADMISSION patch 2/3).
- **Drain:** the sender emits one frame per accepted frame. Inbound, `push_inbound_atomic` gets its own bound `groupBytes + 128 headers` and at most 129 messages, separate from the ordinary 1 MiB / 64, which stay free for others. The receiver takes one part per funded turn.
- **Non-port backbones** (memory, channel, folder): `pump` must route part frames to `AtomicBackboneInbox` before `decode_envelopes`.
- **Open transaction appends** (`flush_apply_outbound`, `from > 0`): the group carries an existing edit id; the receiver refuses it ("reuses an established edit with different operations", `🧩️atomic-ingest.rs`). New rule: disjoint operation ids under a known edit id append to that edit; same ids must be equal; anything else refused.
- **Progress and cancel:** parts sent / total on both sides, cancellable until the last part; a cancelled or cut group commits nothing.

## 4. Hub

- Admission, scope rule, per-part authority, 30 s part deadline: from patch 1. `AtomicSocketEdit` takes `groupBytes`.
- Memory. Today each recipient socket re-encodes the group (`H/🦀️.rs:947`): for N peers about `N × 2 × 8 MiB`. Encode once at publish and fan out `Arc` frames. Add a hub-wide `hubInflightBytes` budget reserved from the first part's declared extent; over it the batch gets a transient refusal before buffering. Refuse read-only roles at the first part.
- Byte-weighted rate limit (today only envelope count).

## 5. TypeScript

Constants from the schema; assembler drops the tool check; group decoder raises the row limit. `documentBackboneWriteBytes` pushes byte by byte into `number[]` and the decoder re-encodes to check canonicality: replace by a presized `Uint8Array` writer. One contiguous `Uint8Array(extent)` at 8 MiB is acceptable.

## 6. Tests (shared vectors first)

`C/🧫️fixtures/🧩️large-edit/🔣️.json`: recipe (sizes, seed, edit id, rows), expected route, part count, SHA-256, refusal code. Third-party check: stdlib `hashlib` oracle (extends `carrier-oracle.py`) and Ajv for the schema.

| Case | Expected |
| --- | --- |
| 255 KiB | ordinary batch |
| 257 KiB | group, 5 parts |
| 3 MiB, one row | group, 49 parts |
| exactly `groupBytes` | group, 128 parts |
| `groupBytes + 1` | refused before publish; Store, history, outbox unchanged |
| cut after half the parts, then resend | nothing committed, then whole |
| queue full | nothing lost, order kept |
| two writers, interleaved sockets | both commit, groups never mixed |
| reload (WAL reopen, hello tail, check-in replay) | one edit |
| undo, redo | one step; no rows resent |

Rust laws (causal, store, DB engine, hub socket) and bun/vitest (assembler, worker, admission) read the same file. Gate: `CARGO_GATE_PRIORITY=3`, one job, 3072 MB.

## 7. Risks, to measure early

1. **16 MiB canonical edit** (`CANONICAL_EDIT_MAXIMUM_BYTES`): the canonical JSON of 8 MiB of diff and inverse may be several times larger. Measure first; either raise it with the schema or lower `groupBytes`.
2. **Store work limits** (`ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES` 1 MiB, PDF photo WorkLimit, funded turns for 8 MiB, port copies per turn): some large edits may be refused earlier, or be slow. Not examined to the bottom.
3. PDF edits carry whole page programs in diff **and** inverse (`../tests/SIZE-LIMITS.md`): 8 MiB is about 4 MiB of page, and every small change to it costs that. Splices remain the real fix.
4. WAL record and transaction sizes, hello tail and catch-up with many 8 MiB groups: never measured.
5. Multi-row edits below 256 KiB still reach peers as separate rows, as today.
6. All four base patches are uncompiled; wgpu may stop settling while parts wait.
7. Released only with hub, hosts and plugins rebuilt together.

## 8. Order of work, once the copy exists

1. Rehearse the four ATOMIC-ADMISSION patches on the copy. 2. Measure risk 1. 3. Schema and vectors, failing tests. 4. Format and decoders. 5. Guest writer and `flush_outbound`. 6. Hub and DB. 7. TypeScript. 8. Deliver `*.patch` here.
