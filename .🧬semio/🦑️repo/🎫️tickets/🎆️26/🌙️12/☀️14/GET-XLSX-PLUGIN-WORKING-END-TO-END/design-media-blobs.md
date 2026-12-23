# Workbook media as content-addressed blobs (design, 2026-12-23)

Not built. Read from the sources; nothing compiled or run.

## Existing mechanism to use (no second one)

- A mutation leaf declares `references()` -> `ImageReference { root, width, height }`; the envelope carries the line.
- `🫧️actor-blobs`: `holds_back` keeps an edit in the outbox until the hub holds what it names, `advance_upload` uploads,
  `resend_after_missing_blobs` retries, `fetch_images` fetches what other replicas name into the folder or staging blobs.
- Blobs are tile trees (`semio-framework-pixels-tiles`). The raster editor writes them from the guest through
  `semio_plugin::host::blob_port` with `ImageTileJob` (encode, one blob request in flight, progress).

## Design

1. A media file is stored as a tile tree of its bytes: width 1024 pixels (4096 bytes a row), height `ceil(len / 4096)`, the last
   row zero padded. No framework change: upload, walk, fetch and cleanup see an image.
2. `XlsxMediaRef { root, length, content_type }`; width and height follow from `length`. `SetSheetDrawing` and `AddSheetParts`
   carry the reference in place of base64 `data`, and their leaves declare `references()`.
3. The workbook holds the reference in place of the part bytes. This is the large part: the OPC part of the snapshot needs a
   second form (bytes or reference), and every reader of part bytes must take it: diff and inverse, pack and SQLite forms,
   export, PDF, viewer, grid figures, thumbnails.
4. Authoring: the job stores the blobs first (the `ImageTileJob` way, with progress and cancel), then emits the gesture.
   `ImageTileJob` lives in the raster plugin and has to move to a domain-neutral crate so that both plugins use it.
5. Receiving without the blob: the figure shows a placeholder with name and size and asks the host to load; the actor's fetch
   already brings it.
6. Undo and redo keep the reference. Export loads the blobs in steps and refuses with the missing name if one is absent.
   Copy to another workbook copies the reference; the receiving document's envelope names it, so its peers get it.
   Offline and reload read the folder blobs.
7. A file imported from disk keeps its bytes in the genesis; only authored media travel as references.

## To settle before building

| Question | Why it matters |
| --- | --- |
| Does the existing cleanup keep a blob that only an undone or a copied gesture names? | a redo or the other workbook must still find it |
| What holds staged blobs of a document without a hub or folder binding across a reload? | otherwise a local document loses pictures |
| May the snapshot's OPC part gain a reference form, or do media move out of `opc.parts` into their own list? | decides how many readers change |

## Until then

A picture above about 186 KiB (one operation as base64) is refused in every document with its size and the limit
(`PICTURE_UNSYNCED`): the guest cannot know whether a document is shared, so the larger local limit is not applied.
