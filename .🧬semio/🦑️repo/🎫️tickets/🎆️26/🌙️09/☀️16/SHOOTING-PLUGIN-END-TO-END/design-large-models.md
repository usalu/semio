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

## 4. What is missing, and who has it

The blob infrastructure is a colleague's work in progress (`RASTER-PLUGIN-END-TO-END`, `design-tiled-pixel-storage-2026-12-22.md`, slice names from there).

| Needed | State on 2026-12-22 |
| --- | --- |
| Blob frames, hub store in five backends, browser store with pinning | written, no client uses them; the notes say no Rust of the hub part was compiled |
| Upload before the edit, resume, `sync.blob-missing` (S4) | sync actors have no blob requests and drop the replies |
| Hub admission per reference | exists for tile trees only as a design; needs a second manifest kind |
| Guest `blob-write` in the browser shell | being published during this session: the callers import `runtime-singletons/guest-blob-effect.ts`, which had not arrived |
| Deleting unreferenced hub blobs | none; a space only grows (S11) |
| Renderers resolving a model by address | none; `World3d` and the native asset loader take URLs, the native one up to 16 MiB |

So the reference must not be switched on yet: a document would name a file that no other machine can fetch, which is worse than today. No parallel transport was built, because it would duplicate S4.

Order once S4 lands:

1. `SMFL` codec beside the tile codec, Rust and TypeScript, one JSON fixture (empty, one byte, 65,536, 65,537, 40 MB), checked with `@noble/hashes`.
2. Hub admission for `SMFL`.
3. `ShootingAsset.source`, schema first; the examples are rewritten by hand.
4. Import and replacement through the paged source; the drop port gets the new maximum from the same constant.
5. Renderers by address, both targets, native response cap from the manifest size.
6. Remove the notice of section 5.

## 5. Built now

- An import or replacement that cannot sync says so, in English and German: the model is stored in this document but is too large to reach other people working on it. Before, nothing said so.
- It is a notice and not a refusal. Declaring the mutations `sync_bounded` would refuse most real models, which work locally today.
- Rule: `previous URL + new URL <= ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` (258,048). Fixture `🧪️tests/🧫️fixtures/🧫️model-sync-size`, checked against Node's base64 encoder.
- The 2 MiB limit is unchanged.
