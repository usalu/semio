# Edit size and referenced payloads — 2026-12-23

## Limits

| Bound | Value |
| --- | --- |
| one committed edit (`DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`, hot message) | 16 MiB |
| channel / pending / retention | 32 MiB |
| one operation (diff + inverse) | 256 KiB |
| batch of several edits | 256 KiB (browser outbox 128 KiB) |
| hub WAL transaction (`DB_IO_MAX_READ_BYTES`, unchanged) | 496 KiB |

A batch cannot reach the hub at 16 MiB: one batch is one WAL transaction. A batch over 256 KiB therefore carries its payloads by reference.

## Format

Schema `blob-ref/v1:<schema>`, payload 32 bytes BLAKE3 then `u64` LE length. No envelope flag, no codec change. Never referenced: `semio.history.transition`, `db.pathmap.v1`, payloads under 1 KiB. Blob routes: `/spaces/{space}/blobs/{hash}` (in the cut's hub).

Module: `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/` (Rust, TypeScript, schema, fixture).
Browser: `…/🏪️store/👷️worker/🫥️payload-transfer/` (`🚚️document/` is the link glue used by `📮️hub-outbox` and `📡️hub-frames`).

## Patches (in this order)

| Patch | Against |
| --- | --- |
| `🩹️cut-edit-size.patch` | `~/.rb/pg` |
| `🩹️cut-payload-reference.patch` | `~/.rb/pg` after the first |
| `🩹️rm-payload-reference.patch` | `~/.rb/rm` |

## Run

- `bun test` on the payload-reference, payload-transfer and batch-cut tests: 8 pass.
- Both cut patches apply to a copy of `pg`'s framework sources; the changed worker modules bundle there with `bun build`.

## Not run or not done

- No Rust compiled. No browser run, no hub run.
- The existing browser-worker suites were not run.
- The law through a hub restart belongs to the hub part (agent a3880af3); the TypeScript law uses an in-memory blob store.
- Upload and fetch progress is logged only (no UI, no German/English text).
- Live `🧪️document-backbone-envelope-batch` fails its `trailing-flags-invalid` row (`truncated` instead of `trailing-flags`): live envelope flag bit 3 (`references`, raster work).
- Live `📮️hub-outbox` does not bundle: `parseImageReferenceLines` is missing from the live `🖼️image-reference` module (raster sync).

## Waiting, cut suites and HTTP law (2026-12-23)

Patches, applied in name order after `cut-edit-size` and `cut-payload-reference` (both new ones apply to `~/.rb/pg`):

- `🩹️cut-payload-status.patch`: status field `payloadTransfer {direction, completedBytes, totalBytes, waiting, paused}`, actor message `payloadTransferPaused`, `PayloadTransferRow` in the sync card (en, de, locale megabytes), `erasableSyntaxOnly` fix in `PayloadStoreRefusal`.
- `🩹️cut-payload-wire.patch`: two defects the suites found, plus the laws.
  - `decodeBackboneMessage` capped every message at the 4 MiB genesis limit, so an 11 MB edit was refused in the worker.
  - The worker wire carried document backbone bytes as one number per byte: about 5.7 s per direction for 11 MB (4.2 s of it encoding on the sending thread). Carried as bytes: about 0.7 s.

Run in an APFS clone of `~/.rb/pg` with all cut patches and the framework JSON of `~/.rb/rm` (node_modules links retargeted into the clone):

- os Vitest config (browser-worker law suites): 810 of 811 pass. The failure is `ActorWorkerInboxInventory` (`🎭️actor-transport`), a plugin shard inventory; none of these patches touches a plugin file. Not run against the unpatched copy.
- replication Vitest config: 24 of 24.
- Transfer, HTTP, worker-wire, row and reference laws (bun): 19 of 19, also in the live tree.
- React renderer config: only its default quick suite ran (1 pass, 37 skipped); this says nothing about the card.
- `tsc` over worker, ShellSync, check-in sync and the new tests: no errors in the files touched; 84 errors elsewhere.

Not done: browser run, hub run, Rust. Cancel and retry are not clicked in any test (the row is rendered statically; pause behaviour is tested on the transfer itself). The live tree was not typechecked.

## ✏️ One edit: 16 MiB → 64 MiB (2026-12-23)

One constant: `EDIT_MAXIMUM_BYTES = 64 MiB` (`📡️replication/🆔️ids/🦀️.rs` and its new twin `🟦️.ts`). Applied to live and `~/.rb/rm` (Rust, JSON, Cargo). Recut: `🩹️edit-size-64.patch` holds the Rust/Cargo/JSON hunks against rm before this change (already applied in rm: do not apply there again) and the TS hunks against `~/.rb/pg` as of 05:49, which already contains the earlier `cut-*` patches; `~/.rb/pg` was not written.

### Limits on the path

| Limit | Where | Old → new |
|---|---|---|
| `EDIT_MAXIMUM_BYTES` | replication ids | new, 64 MiB |
| `CANONICAL_EDIT_MAXIMUM_BYTES` (seal) | `🧵️canonical/🔏️seal` | 16 → 64 MiB (= constant) |
| `CANONICAL_EDIT_MAXIMUM_BYTES` (store) | `🏪️store/🧵️canonical-edit` | 16 → 64 MiB (rm; live re-exports the seal's) |
| `ARTIFACT_STORE_EDIT_MAXIMUM_BYTES` | `🏪️store/🎮️one-item` | derived, 64 MiB − 64 KiB |
| `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`, per payload | Rust causal codec, TS `🧮️backbone` | 16 → 64 MiB |
| `DOCUMENT_BACKBONE_PENDING_MAXIMUM_BYTES`, channel, sync retention, plugin binding | `🔗️causal`, `📡️replication/🟦️.ts` | 32 → 128 MiB (two edits) |
| `BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES` | wire-contracts | 16 → 64 MiB |
| `INVOCATION_RESULT_PACK_MAXIMUM_BYTES` | command ingress, TS packs | 8 → 64 MiB |
| `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` | spr channel archive, wire-contracts | 16 → 80 MiB (edit + 16) |
| `ARTIFACT_MAILBOX_BYTES`, archive history allocation | derived from archive | 80 MiB + 64 KiB, 160 MiB |
| `DOCUMENT_ARCHIVE_CONTIGUOUS_REOPEN_MAXIMUM_BYTES` | reopen route | stays 4 MiB (was archive/4) |
| `AUTHORITY_MAX_OPERATION_BYTES`, `AUTHORITY_MAX_PAIR_BYTES` | hub artifact authority | 64 → 80 MiB |

Already ≥ one edit or not holding a whole edit (unchanged): referencing cut 256 KiB, op limit 256 KiB, hub blob 1 MiB, hub outbox batch 128 KiB, `CHECK_IN_REPLAY_BATCH_BYTES` 16 MiB (a larger edit replays alone), `AUTHORITY_MAX_CODEC_TEXT_BYTES` 64 MiB (equal), atomic-hub checkpoint 64 MiB (equal), `COMMAND_MAXIMUM_BYTES` 8 MiB (command pages, not the edit), envelope count 8192, websocket frames (referenced frames are small).

**Still below one edit:** `ATOMIC_BACKBONE_MAXIMUM_BYTES` = 2 MiB (`🧩️atomic-group.rs`), used by atomic tool groups (`{app}#original-media`). Raising it changes inline part arrays; not done.

### Memory for one 64 MiB edit

Measured, TS codec only (66 MB batch: encode batch, encode message, parse): Node 24 peak RSS 2.3 GB, bun 2.9 GB. It completes, but it is the weakest step:
- `🧮️backbone/🟦️.ts:91` writes the batch into a `number[]`, `:121` copies it to `Uint8Array`; `:233` decoding re-encodes the whole batch to check canonicity and `:236` slices it again.
- `🛰️backbone/🔀️message/🟦️.ts:43` the message writer is a `number[]` too; `:147` parse re-encodes the whole message.
- Worker: the pending batch (`📮️hub-outbox/🟦️.ts:115`) keeps the inline payloads until the ack beside the referenced encoding (`🚚️document/🟦️.ts:51`, blobs are views).
Fixing the two writers to a sized `Uint8Array` and comparing in place is the next step if tabs run out of memory. No browser run.

Guest (512 MiB linear memory), from reading, not measured: the `Edit` itself; `forwards_fingerprint` is a full JSON copy (`🛰️history-lane-commands-and-outbound/🦀️.rs:90`); `:93` builds the inverse as a `Value` tree (`inverse.to_value()` then `from_dsl_value`); the encoded result `mutations` is one contiguous `Vec` (`🔀️plugin-exchange/🦀️.rs:189`); channel pending retains up to 128 MiB. While byte chunks are number lists, a value tree costs one node per byte: a 64 MiB edit is unlikely to fit the guest if any step materialises forwards as a tree. **The guest is not proven at 64 MiB.**

Hub: live commands are referenced (small). Check-in restores the payloads into the rows (`🫥️referenced-payload/🦀️.rs:101`, one copy), encodes the replay batch from them (`:132`, second), and `📌️check-in/🦀️.rs:95-113` holds the batch, the decoded operations and the input and output pair (pair ≤ 80 MiB): several hundred MB peak for one check-in.

### Byte chunks in canonical JSON

Yes, number lists. `ByteBuffer` (`📸️remodel/…/📸️snapshot/🧮️buffers/🦀️.rs:78`) is a transparent `Vec<u8>` with derived `ToValue`/`CanonicalJsonTree`, so each byte is one JSON number (~3.6x). The framework already has the base64 form: `DslValue::Bytes` prints as a base64 string, `semio_framework_value::bytes` reads base64 or a number array, `ArtifactCanonicalOctets` is the canonical tree node, DSL record shape `Bytes64` (which `ByteBuffer` already declares).

Switching takes (not done): hand-written `ToValue`/`FromValue` (+ controlled) through `semio_framework_value::bytes` and `CanonicalJsonTree` through `ArtifactCanonicalOctets` for `ByteBuffer`; the serde form likewise; `$defs.ByteBuffer` in the three JSON schemas → string with `contentEncoding: base64` (GraphQL/proto already say octets); check the TS `{k:"bytes"}` decoder's input; regenerate the fixtures with number arrays in the remodeling tests. Content ids hash raw bytes, so they stay. Ratio 3.6x → 1.34x, so 64 MiB holds ~48 MB of content instead of ~18 MB, and the per-byte value nodes disappear.

### Verification

- TS in a clone of pg with the patch: os vitest 810/811 (the one failure, `ActorWorkerInboxInventory`, was there before this change), replication 24/24, bun laws 20/20. Patch replay on a copy reproduces the target.
- Live tree: os vitest 757 passed, 25 failed (before the test timeout/size updates for two of them); the same suite passes in the clone, so they come from other live differences; not bisected. Live replication config fails to load one suite on a missing `history-load` fixture (not this change).
- No Rust was compiled by me. a3880 found one missing dependency (`semio-os-channel-archive` → replication ids), fixed in live and rm.
- Existing inconsistency, not changed: `🎟️admission/🦀️.rs:48` asserts the fixture `transportLimit` equals the 8 MiB guest answer ceiling; the fixture said 24 MiB before and says 120 MiB now.

## 🧮️ Follow-ups (2026-12-23)

**TS codec without `number[]`** (`🩹️edit-size-codec.patch`, base: pg + the backbone hunk of `🩹️edit-size-64.patch`; applied in live): one walk per format, run to measure, fill a sized `Uint8Array`, or compare (`encodeSized`, `matchesEncoding` in `📡️replication/🚪️io/💾️binary/🟦️.ts`). Parse borrows the message's byte field. Law: `💾️binary/🧪️tests/🪡️sized-walk` (varints against protobufjs).
Measured, 66 MB batch, Node 24: the three-step run peaks at 0.44 GB resident and 0.26 s (before: 2.3 GB, about 2.6 s). Per step, live data including its input: encode batch 2x, encode message 2x, decode batch 2x, parse 3x (input, owned message copy, payload copies). Parse is at 3x, not under it; dropping the returned message copy would give 2x.

**Admission bound** (`🩹️admission-transport.patch`, applied in live and rm): `transportLimit` is one host answer (8 MiB, the Rust assertion was right); an archive travels in 4 KiB ingress pages, so the law now bounds `ingressPageBytes` instead of the base64 of a whole archive.

**Checks**: pg clone with the codec patch: os vitest 810/811 (`ActorWorkerInboxInventory` as before), replication 24/24, bun laws 20/20; `admission.test.ts` 3/3 live. No Rust run (one Rust assertion added, not compiled).

**ByteBuffer → base64: not started.** Free disk fell to 1.2 GB (stop line 4 GB). a3749 reports no gap on the encoder side: the canonical tree already emits octets in bounded windows; return what `ArtifactCanonicalOctets` returns, including `canonical_tree_octets`.

**Seen, not mine**: live `🧮️backbone/🟦️.ts` decodes a `references` line (flag 8) that its encoder never writes, so such an envelope is refused as noncanonical.

## 🧱️ ByteBuffer as base64 (2026-12-23)

`🩹️byte-buffer-base64.patch` (applied in live and rm; TS hunks still to reach pg). `ByteBuffer` is one base64 string in canonical JSON and serde, intrinsic octets in the value form and on the canonical tree (bounded windows, a3749's cursor); the DSL record shape was already `Bytes64`. Number lists are refused, nowhere read. Only remodel uses it. Schema: `$defs.ByteBuffer` in the artifact JSON schema (the two others `$ref` it; GraphQL and proto already said octets). TS JSON codec decodes/encodes with `@semio-tech/framework/io/base64` (the package now re-exports `base64StandardEncode`). 290 fixture files rewritten span by span (only the octet lists changed). `.dsl.semio` assets already print base64.
Law: `🧮️buffers/🧫️fixtures/🔣️.json` (base64, content ids computed by an independent script), TS rows in the schema suite, Rust in the remodeling unit tests.
Content ids hash raw bytes and asset ids hash `mime␟data`, neither the JSON form.

Parse copy (`🩹️edit-size-parse-copy.patch`): the admitted `message` is the caller's array; only `parseInboundDocumentBackboneMessage` still copies. Parse now allocates 1x its input (live data 2x).

Checks: remodel vitest 1437/1437, SQLite bun 27/27, 2584 durable artifacts of the fixtures valid against the schema. Live os vitest 33 failures, the same set with the codec and the parse change swapped out (another worker's byte-reference work in progress). No Rust compiled yet: `🐍️cargo-byte-buffer-test.sh` waits for more than 4 GB free (log `🗑️generated/byte-buffer-test.log`).

### 🦀️ Native results (2026-12-23)

Library tests: model 2, remodeling 45 (both ByteBuffer laws, SQLite), examples 3, editor 8, diff 14, mutations 26, io 7, schema 2 — all pass. Session 31 pass, 3 fail (turn timing 796 of 28034 ≥ 8 ms; "Resumed …" label differs from the run table; 46319 traced elements against 45507 in the fixture); not compared with a baseline, sources being edited by another worker.
`editor` integration target, filtered to mesh/texture/durable/content/asset/snapshot/demo/preview/export: 22 pass, 1 fail (`shared_picker_switches_load_distinct_snapshots_without_history_edits`, "a loaded example has no edit steps"), 1 ignored, 106 not run. The unfiltered run was terminated (SIGTERM) while compiling.
`📏️edit-size` corpus moved to the 64 MiB boundary (live only; in no patch), 6/6.
