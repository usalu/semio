# Large content in one user action (2026-12-23)

Read in source and computed. Nothing built or run. No source changed for this plan.

## 1. Canonical bytes of one content leaf
`ByteBuffer` is `Vec<u8>` and the canonical JSON tree writes it as a **number array** (`impl ArtifactCanonicalJsonTree for Vec<T>`, `u8` as `U64`), not base64. Measured digits plus comma per byte: JPEG 3.47, PNG 3.42 (36 orbit frames), packed positions 3.57, packed indices about 3.8, `f32` points 3.52, `f32` colours 3.59.

So one 4 KiB leaf is about 14.3 KB canonical and one `append-content` op (16 leaves, 64 KiB raw) about 229 KB.

| One edit | raw content | canonical | times 16 MiB |
|---|---|---|---|
| 30 stills of 2 MB | 60 MB | about 210 MB | 12.5 |
| 200 stills of 2 MB | 400 MB | about 1.4 GB | 84 |
| mesh 500k triangles + 2048 JPEG + 200k dense points | about 9.5–12.5 MB | about 33–44 MB | 2–2.6 |

About 4.8 MB of raw content fits one edit. The mesh row assumes 250k shared vertices (atlas seams raise it), a 1 MB texture, and 3 MB of unpacked `f32` colours in the upper value. Stills are stored as `prepare_photo` leaves them; the table assumes 2 MB stored. An inverse that restores removed content counts again, so replacing an earlier result can double an edit.

## 2. Where the limits are
| Limit | Value | Where |
|---|---|---|
| Canonical edit (digest and checkpoint restore) | 16 MiB | `📡️replication/…/🔏️seal` `CANONICAL_EDIT_MAXIMUM_BYTES` |
| One synced operation, forward and inverse | 256 KiB | `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES` |
| One synced edit, hot backbone message | 1 MiB | `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` |
| Document archive on reopen | 16 MiB | `📡️spr/🧵️channel/📦️archive` `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` |
| Native folder archive reopen (WGPU shell) | 8 MiB | `NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES` |

The 16 MiB edit limit is a Store bound, not a hub or memory measurement. `sync_bounded` marks mutation variants that grow with the gesture: the Store then refuses, before recording, an operation above 258,048 bytes or an edit above 983,040 bytes. Remodeling declares none, so an oversized edit is recorded locally and can only fail later at the sender.

## 3. Options
**A. Content-addressed pieces outside the log.** The edit names root and size only.
- Already being built for raster and draw: `ImageReference{root,width,height}`, `Mutation::references`, envelope `references`, `🔲️pixels/🧱️tiles`, the `📁️filesystem/🫙️blob-folder` store, blob wire frames and a hub service (`RASTER-PLUGIN-END-TO-END` notes).
- Missing there (their notes of today): no client uploads or fetches; a shared space refuses batches with `references`; the mechanism stores decoded RGBA8 tiles, not original files or arbitrary bytes.
- Effort: large. Remodeling needs a byte-blob reference (root, size) beside the image reference, the mutations, snapshot, TypeScript and fixtures, stored through the guest `blob-write`/`blob-load` effects that both hosts now serve.
- Risk: it depends on framework work owned by others; blob garbage collection and hub upload are not done.

**B. One action as a group of edits below the limit.** The Store has tool transactions (`AppendTransaction`, `CommitTransaction`), but they build **one** edit; a group of several edits undone as one would be new.
- It does not work at all for this: every byte still goes into history and snapshot, and a document archive above 16 MiB (8 MiB natively) cannot be reopened. 30 stills are 60 MB even in binary. It also keeps the 1 MiB sync limit per edit.

**Raising the constant** has the same defect as B: the edit would be accepted and the saved document could not be reopened. Not recommended, also not as the acceptance step.

## 4. Choice: A, reusing the raster blob store
No second store. Order:
1. Agree with the owner of the blob mechanism on a byte reference (`root`, `size`) for non-image content and on who finishes client upload.
2. Test first: fixture and law "30 stills of 2 MB are imported and a 500,000 triangle mesh is finalized; each is one edit below 256 KiB per op and 1 MiB per edit, one undo removes it, save and reopen restore it". Byte counts checked against a third-party BLAKE3 and JSON encoder.
3. Stills: keep the original file as a blob; `append-content` leaves are replaced by the reference.
4. Run results (mesh, texture, dense points): encode to blobs from the reconstruction session in turns, with progress and cancel; publish references only.
5. Declare the remaining remodeling variants `sync_bounded`, so anything too large is refused before it is recorded.
6. Readers (viewer, exporters, engine) read blobs through one port that can answer "pending".

## 5. Acceptance build meanwhile
No safe small step lifts the limit. What is safe now: refuse an import or finalize that would exceed the budget, before the work is recorded, with the existing EN/DE notice `sync.edit-too-large` plus the count of stills that fit; and keep acceptance data small (about 4.8 MB of raw content per action, and the whole document under the archive limit).
