# 🧱️ Models of tens of megabytes in Shooting (design, 2026-12-23)

Design only, except for section 5. "Read" means read in source, not run.

## 1. Where the limits come from (read)

| Limit | Value | Where |
| --- | --- | --- |
| Picker and drop | 2 MiB | `SHOOTING_ASSET_FILE_BYTES`, `✏️editor/🎮️commands/📦️asset` |
| Import staging | 4 MiB | `IMPORT_STAGING_MAXIMUM_BYTES`, kernel |
| Import job input | 4 MiB + 4 KiB | `SHOOTING_FILE_IMPORT_RAW_BYTES`, `✏️editor/🧵️retained-commands` |
| Command wire | 8 MiB | `📡️replication/📡️wire/🎮️command/📥️ingress` |
| **One synced operation, forward and inverse together** | **262,144 bytes** | `DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES`, `📡️replication/🚪️io/💾️binary/🔗️causal` |
| One synced edit | 1 MiB | `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`, same file |
| Archive on reopen | 16 MiB | `📡️spr/🧵️channel/📦️archive/🧬️schema` |
| Native WGPU asset response | 16 MiB | `♾️infinite/🌍️world/🧱️scene/📡️asset-io` |

The tightest limit is not the 2 MiB of the picker. The file is a base64 data URL inside `CreateAsset`, so an import above **193,512 bytes** cannot sync. Shooting's mutations are not declared `sync_bounded`, so the store accepts the edit locally and the sender refuses it later. Replacing a model is tighter, because the inverse carries the old file too.

Raising the 2 MiB would therefore only produce more documents that stay on one machine.

## 2. Decision

A model is an immutable file outside the log. The document holds a reference.

```
ShootingAsset.url  ->  ShootingAsset.source = Url(string) | File(BlobRef)
BlobRef            = { hash, size, mediaType }              existing schema, 🧬️schema/🗿️artifact-reference/📦️blob
hash               = BLAKE3 of the manifest
manifest           = "SMFL" u8 version=1, u64 size, piece hashes (32 bytes each), in file order
piece              = 65,536 raw bytes, the last one shorter
```

- 65,536 is the blob size of the new wire (`BLOB_BYTES_MAXIMUM`), the guest's largest contiguous request and the page size of the paged file source, so nothing is paged twice.
- One manifest blob names at most 2,047 pieces (13 + 2,047 x 32 = 65,517 bytes), which is 127.9 MiB. That covers tens of MB without a tree. A larger file is refused by name.
- `CreateAsset` and the replacement stay ordinary events of a few hundred bytes. Undo of a replacement restores the old reference; nothing is uploaded again.
- Equal files are stored once, because the address is the content.
- The file is never inside a command, a mutation, a snapshot or the archive.

Not chosen: a chunked sequence of mutations (every chunk stays in the log, in every replay and in every archive); a larger operation limit (it is a shared protocol bound and the 16 MiB archive is next).

## 3. Flow

1. Picker and drop hand the file to the paged file source (64 KiB pages, 512 MiB transport ceiling), which natural file actions use already. Progress and cancellation are those of that path.
2. Each page is hashed and written with `blob-write`; the manifest is written last. A cancelled import leaves unreferenced pieces and no event.
3. `CreateAsset { source: File(ref) }` is committed only after the manifest is stored locally.
4. The outbox sends `BlobQuery` for the manifest's pieces, `BlobPut` for the missing ones, then the edit. `sync.blob-missing` means upload and resend, never withdraw. After a lost connection the query is the resume point.
5. The hub admits the edit only if the manifest and all its pieces are stored for the space.
6. A renderer resolves `File(ref)` by address: local store first, then `BlobGet` in batches of 64, verified per piece, shown as "loading n of m". A model that has not arrived shows its placeholder box and never blocks the scene.

## 4. The blob transfer that has arrived (read 2026-12-23, 05:20)

`ST` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. The files date from 03:58 and are still being worked on. I changed nothing there. Their TypeScript tests pass here (8 of 8). I compiled no Rust.

### What it does

- **Upload before the edit.** An outbox that names images waits until the hub holds all their blobs: `hubImagesHeld` in `ST/👷️worker/🫧️blob-transfer/🚚️document`, `holds_back` in `ST/🔄️sync/🖥️native/🎭️actor/🫧️actor-blobs`. It asks for up to 1,024 addresses at once and sends only the missing blobs, 8 in flight.
- **Resume.** After a lost connection it asks again, so nothing that arrived is sent twice.
- **`sync.blob-missing`** keeps the edit, uploads and sends again. After 3 misses in a row it stops and says so.
- **Progress, pause and resume** per document (`blobUpload` status, shown in the React Sync panel).
- **Download.** Blobs named by other people's edits are fetched, 64 per request, one request at a time, each checked against its address.
- **Folder documents.** Blobs are written before the archive that names them.
- **Guest port.** `BlobTransfer` (`🔌️plugin/🌐host/🫙️blob-port`) writes or loads one blob from inside a cancellable command. `BlobDemand` arms one load per document revision. No plugin uses either yet.

### Why Shooting cannot use it as it is

It carries **images only**, at every step:

| Step | What it accepts today |
| --- | --- |
| Envelope reference line, `MutationKind::references` | `<root>:<width>x<height>` (`ImageReference`) |
| Walk from root to blobs, both transfers | `TileBlobKind` = `Root`, `Node`, `Tile` (`blob_links` in `🔲️pixels/🧱️tiles`) |
| Folder writers, native and browser | the same walk |
| Hub admission, `🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob` | the same walk; anything else is refused as malformed |

Declaring a model as an image would get past the names but not the checks: a tile of one repeated value is refused as malformed, and a tile must have its exact pixel size. Zero-filled stretches and the short last piece of a GLB break both rules.

The frames, the hub store, the upload window, the resume rule and the guest port do not depend on images and can be used unchanged.

### Request to the owner of the transfer (g1-m18)

1. **A second reference kind.** Widen `ImageReference` to a stored reference: image `<hash>:<width>x<height>` as now, or file `<hash>:<size>`. Rust and TypeScript, same canonical order.
2. **Two more blob kinds** in the shared walk: `Manifest { size }`, whose links are its pieces, and `Piece { bytes }`, a leaf checked for length and address only. The walk then belongs in a module of its own rather than in `🧱️tiles`. Upload, download, folders and hub admission follow without a rule of their own.
3. **Blobs of a document that is opened, not edited.** Only edits received after opening start a fetch (`fetchRemoteImages`, `fetch.add`). For a document that starts from a checkpoint, the guest has to ask blob by blob, with an 8 second limit each. A 40 MB model is 640 pieces. The opening document should name its references, or a want should accept a root and walk it.
4. **The wasm sync actor** (`ST/🔄️sync/🌐️wasm/🎭️actor`) keeps an edit the hub refuses for missing blobs, but ignores blob replies and uploads nothing. Either it gets the transfer or it is confirmed that no client uses it.

Point 3 matters for images as much as for models.

### What Shooting has to do

| Step | Needs |
| --- | --- |
| 1. `SMFL` codec, Rust and TypeScript, one fixture (one byte, 65,536, 65,537, 40 MB), checked with `@noble/hashes`; an empty file is refused, because the hub refuses empty blobs | nothing, can start now |
| 2. `ShootingAsset.source = Url or File(BlobRef)`, schema first; examples rewritten by hand | nothing, but must not be switched on before 1 and 2 of the request |
| 3. `references()` on `CreateAsset` and on the replacement, naming the new and the old file | request 1 |
| 4. Import as one retained command: read a page, hash it, `BlobTransfer` it, next; manifest last; then the mutation. Cancel closes the pending transfer and leaves no event | guest port, present but never run by a real plugin |
| 5. Renderers resolve `File(ref)` through the local blob store, else ask; placeholder box and "loading n of m" meanwhile | request 3 |
| 6. Native asset loader takes its cap from the manifest size instead of 16 MiB | nothing |
| 7. Raise the import limit, one constant for picker and drop; remove the notice of section 5 | all of the above |

`references()` has to include the old file, because undo restores it.

Expected upload cost, calculated and not measured: 8 x 64 KiB per round trip, so 40 MB takes 80 round trips, about 4 s at 50 ms plus the line speed.

### Still missing for everyone

- No real plugin has written and read back a blob through a guest yet.
- The hub never deletes a blob, and a space holds at most 4 GiB. Replaced models keep counting.
- Blobs a guest writes in the browser stay pinned under `guest:<plugin>`; I found nothing that releases them.
- Copying a document, the clipboard and archive export do not take blobs along (from the Raster notes, not checked again).
- A native Sync panel that shows upload progress: not found in the WGPU shell.

## 4b. Order

1. Now, independent: steps 1 and 6.
2. After request 1 and 2: steps 2 and 3, together with one test in which two clients on one hub exchange a 40 MB file.
3. After request 3: steps 4, 5 and 7.

The reference must not be switched on earlier: a document would name a file no other machine can fetch, which is worse than today. No transport of our own was built, since it would duplicate this one.

## 5. Built now

- An import or replacement that cannot sync says so, in English and German: the model is stored in this document but is too large to reach other people working on it. Before, nothing said so.
- It is a notice and not a refusal. Declaring the mutations `sync_bounded` would refuse most real models, which work locally today.
- Rule: `previous URL + new URL <= ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` (258,048). Fixture `🧪️tests/🧫️fixtures/🧫️model-sync-size`, checked against Node's base64 encoder.
- The 2 MiB limit is unchanged.
