# 🖼️ Image content kept once (design, geometry, 2026-12-25; code after version 2)

## Problem
An edit that creates an image (import, paste, merge, flatten, resize, fill) carries its pixels in the edit, forward and inverse, and the snapshot carries them again. Saving prints the whole history into one `String` (`print_ops_log`, `🏪️store/🚪️io/📝️text/🗒️…`), so the guest needs the old and the new buffer at once: merge down on 4 MP traps in `rust_oom` (`print_document_pack`). The archive is about 2.6 × raw, which is why the image budget, the 128 MiB ceiling and the "document is full" guard exist.

## What the store already has (not used by raster: no reference in the plugin)
- `StoredReference` = `ImageReference { root, width, height }` (tile tree) or `ByteReference { root, byte_size }` (`📡️replication/🎮️mutation/🖼️image-reference`, `🧱️byte-reference`).
- One envelope line naming an operation's references (`ENVELOPE_REFERENCES_MAXIMUM_BYTES`).
- A blob cache with sweep and collection in the store worker.

Not checked: how complete the tile-tree writer and the folder/hub transport of blobs are. That decides the effort.

## Design
1. **Schema first.** A raster asset is `{ mime, reference: ImageReference }`; pixels are tiles (256 px, content addressed). Mutations name references only; an inverse costs one reference.
2. **Writing.** A command puts its new tiles into the blob store page by page, then commits the mutation naming the root. Tiles equal to the previous image keep their address, so a small stroke adds a few tiles.
3. **Archive.** History stays text and small. Blobs travel beside it as binary pages, each written and released on its own; the archive is produced and read as a stream, never as one buffer.
4. **Reading.** The guest asks for the tiles it draws; a missing tile is a visible "loading" state, not a failed document.
5. **Collection.** A blob lives while any history entry names it; the existing collection runs over references.
6. **Sync.** Operations stay small; tiles are fetched by address. This also removes the "stays on this device" case.

## Order of work
1. Law (language agnostic): the archive grows by at most one image per distinct image, however often edits name it; TS oracle with Node's SHA-256.
2. Streamed `print_ops_log` / archive writer (removes the doubling buffer on its own; smallest useful step).
3. Raster schema to references; all entry ways through one "store image" call.
4. Remove the image budget's 2.6 factor and set the guard from blob plus history bytes.

No migration (greenfield): fixtures and examples are rewritten by hand.

## Until then
1 GiB guest memory is expected to carry a 4 MP merge (not proven); the guard and budgets stay.

## Later
The `ops` export still builds the whole text log as one buffer (`print_document_pack`); stream it the same way as the archive. Saves use `print_document_save` (no text log) since the 06:00 freeze.
