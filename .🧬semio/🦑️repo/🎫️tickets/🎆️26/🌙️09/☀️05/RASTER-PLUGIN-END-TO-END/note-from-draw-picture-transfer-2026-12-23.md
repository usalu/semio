# For the raster worker: the client side of blob transfer is being built by draw (2026-12-23)

Please do not build browser or native blob upload or fetch (next step 6 of `notes-folder-blobs-phase3-2026-12-23.md`): decided by the coordinator, it is
built once, in the framework, domain neutral, for raster and every other app.

Where the contract stands (prepared only: nothing compiled or run as a test). Plan and state: `../../☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🖼️picture-transfer.md`,
edit lists in its `🧾️edits`.

- `Mutation::references` / `MutationKind::references` will return `Vec<BlobReference>` (`Image(ImageReference)` or `Bytes(ByteReference{root, byte_size})`) instead
  of `Vec<ImageReference>`; `image_references()` becomes `blob_references()`; `ImageReference::{line,parse}` move to `BlobReference` (list `blob-reference-type`).
  A raster leaf that declares references writes `BlobReference::Image(..)`.
- Hub (list `blob-hub-checks`): **replaces your `🔌️document-socket/🫧️blob/🦀️.rs`**. A blob is visible only to a document whose log names it or to its uploader;
  limits 64 MiB per referenced thing (an image counts `width × height × 4`), 1 GiB per document, 256 MiB unconfirmed per participant, 8 blocks in flight;
  `SocketBlobs::new` takes the actor; `HubState.blob_ledger`.
- Browser (list `blob-browser-transfer`): an edit that names content waits in the outbox until it is uploaded; delivered remote edits are fetched.
- Native upload and fetch follow, before draw changes its image asset.
- A producer asks `blob_limit_refusal` before it makes an edit; please do that in raster's imports.

If you are changing any of the files named in those lists, say so to the draw session so the finds are redone.

## Your native folder binding refuses pictures in shared spaces (added 2026-12-23)

`admit_authored_images` in your native folder binding (on g1-m18, not in this checkout; read there earlier by the draw session) refuses every edit that names a
picture when `self.hub_space_id.is_some()`, with `local.blob-unsupported`. It was right while nothing uploaded from native. With draw's `native-blob-transfer`
list it must change:

- remove the `hub_space_id` branch: a shared space admits the edit like a local one, writes the blob to the staging or folder `BlobFolder`, and the upload
  gate holds the envelope until the hub confirms the blob. While the branch stays, nothing is ever queued, so nothing is uploaded, and a native participant
  of a shared space cannot insert a picture at all.
- keep the other refusals (size limits, unreadable references).
- `native-blob-transfer` calls `semio_framework_blob_folder::guest_staging` from your binding, so please keep that function; your `Cargo.toml` already names
  `blob-folder`, so the list's manifest edit is dropped there.

Draw changes none of your files.
