# Tile storage and undo size

Topic `tile-storage`, 2026-12-22. `X` and the ticket folder as in `implementer-brief.md`; `RO` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned`. Nothing was compiled or timed. All sizes below are arithmetic, not measurements.

## Outcome against the request

| Wanted | State |
| --- | --- |
| Undo entry holds only old pixels of what changed | Done for the normal case: the changed pixels as runs, about 4 bytes per pixel plus 8 per run. |
| Commit cost in proportion to touched pixels | **Not done.** Needs the tile format below. |
| Unchanged tiles shared between versions | **Not done.** Same reason. |
| Undo and redo restore exact bytes | Tests written, not run (Rust). |
| Users and windows converge on the same bytes and identity | Identity function and forward ops unchanged; see "Undo with two users". |

## Undo with two users

The reported hazard (A undoes and the stored rectangle erases B's pixels) does not occur through document Undo, read in source, not run:

- `Undo` appends a `Revert` transition and the projection is re-folded from the **forward** ops without A's edit (`undo_lane_position`, `adopt_tail_step`/`live_prefix_state`, `EditReplay`, all in `💻️os/🔨️modules/🏪️store`). `Redo` appends `Reinstate` and folds A's forwards again at their original clock position. Undoing another actor's edit is refused (`ForeignEdit`).
- No store, plugin or hub path applies `Edit.inverse` to a raster document: it is serialized, hashed and sent in envelopes. The hub's `undo` reads inverses only for its pathmap schema. So the old `expected_image_key` rows never refused anything on Undo either.
- Rule that results: **the later edit is kept and re-applied to the document without the undone one.** It converges because every replica folds the same log in the same order.
- For brush and eraser, a pixel's result depends only on that pixel, so Undo changes only pixels A changed. For flood fill and filters, B's replayed edit can cover a different area on the new base, so pixels A never changed can differ after A's undo. That follows from replaying intents and is **not** changed here.

The stored rows are still made safe for any other consumer: `write-pixel-region` now names exactly the changed pixels, so applying them never touches a pixel the edit did not change. It has no compare-and-swap: applied directly after a later edit of the same pixel, it would overwrite that pixel. Nothing applies it that way today.

## What was confirmed in source

- Commit path of the running app: `✏️editor/📬️store-preparation` -> `RasterOneItemApply` -> `RO/🧩️mutation-candidate` -> `RasterPixelMutationWork` (`RO/🔲️pixel-publication`) with `RasterPixelResultWork` (`RO/🔲️pixel-result`). History replay uses the same candidate (`📬️store-preparation/🔁️replay`). The synchronous `painted`/`filed` in `🔺️diff/🖌️repaint-canvas` is the reference (leaf `diff`/`inverse`) path, not the live commit. The audit's "synchronous in one path" is therefore not the live cost.
- Identity: asset key `image-<16 hex>` and child id `raster-asset-<16 hex>` are a SHA-256 prefix over all decoded fields, including every pixel byte (`🔑️content-hash`). A commit copies the whole image and hashes it, in grants.
- Sharing: versions share an image only as a whole `Arc<SemioImageSnapshot>`, whose frame is one contiguous `Vec<u8>`.
- Undo entry, live path: it was `AddLayerAsset(old image)` + `ChangeLayerPixels` + `RemoveLayerAsset(new)`, holding the old image as an `Arc` alias (64,000,000 bytes on 4000x4000, serialized in full).
- Undo entry, reference path: already a `write-pixel-region`, over the whole changed rectangle.
- Sync: the forward mutation is the intent (stroke points and brush). Each replica repaints and derives the same key.

## Changed

- Payload: `write-pixel-region` has a new field `runs` (bytes: little-endian `u32` `(start, length)` pairs over the rectangle, ascending, disjoint; empty = every pixel); `samples` holds the named pixels only. Changed with it: leaf Rust and JSON schema, TS, GraphQL, proto, text DSL and grammar, binary borrowed projection and original receiving, constructors, feature vectors. There is no sqlite form of mutations. The diff stays a dense rectangle composed from the base, so the diff forms are unchanged. A malformed `runs` is the existing `mutation.invariant` refusal, so no new fault notice.
- Leaf helpers `pixel_runs`, `covered_pixels`, `push_pixel`, `restoration`; used by the `write-pixel-region` and `paint-stroke` inverses. `fill-region` and `fill-selection` invert through `painted_inverse` (whole image, key-guarded), unchanged.
- `RO/🔲️pixel-compute`: applies sparse writes.
- `RO/🔲️pixel-publication` and `🧱️region-inverse/` (new): when the replaced image would leave the pool, the undo entry is one sparse `write-pixel-region`. Phases `Scan`, `ReserveSamples`, `Samples`, `Region`, at most 32 KiB per step.
- `X/🧬️schema/🔺️diff/🖌️repaint-canvas`: `painted` no longer clones the pixel buffer to overwrite it; `inverse_pixel_region` reads the shared image.
- Tests: `RO/🧪️tests/undo-regions.rs`, `undo-regions.test.ts`, `two-user-undo.test.ts`, fixtures `undo-regions.json` and `two-user-undo.json` (generators `tile-storage-fixture.ts`, `two-user-undo-fixture.ts` in the ticket), `[[test]] undo_regions` in the host `Cargo.toml`.

## Where the whole image is still kept

The old whole-image rows remain when a region cannot restore the exact document:

- the replaced asset is not filed under its own content (`create_raster_id` keys from `🚪️io/🧩️composite-and-media`, example ids, `add-layer-asset` with a chosen id). This costs one full image on the first edit of such a layer; later edits are content keyed. Fixing it means filing imports under their content key, in `🚪️io` and `🎞️reserved-import` (owned by others);
- `transform-image` (the extent changes);
- the painted result equals an image already in the pool;
- a first image on an empty layer or mask (the old rows hold no pixels there).

A shared old image keeps the old two rows, which hold no pixels.

## Not met

- No store-level two-actor test (two `RasterStore`s on a backbone, A undoes). The Rust two-user tests model Undo as folding the forwards without A, which is what the store code does, but do not drive the store.
- Flood fill and filters after another user's undo, as above.
- Generated schema catalogues were not regenerated.

## Costs added

One compare over the search window per commit, then one pass over the changed rectangle. For a mask stroke or a filter the window is the whole image. Document Undo does not apply these rows, so its cost is unchanged by this work.

## Design for real tile storage (not implemented)

1. Image payload: 256x256 tiles, each an `Arc<[u8]>` with its SHA-256. A new version clones the tile table and replaces touched tiles only.
2. Identity: SHA-256 over the header fields plus the tile digests in row order. A commit then hashes touched tiles plus 32 bytes per tile (244 tiles at 4000x4000).
3. Document format: **every asset key and child id changes**. Content hash in Rust and TypeScript, io text/binary/sqlite, all fixtures.
4. Mutations: `write-pixel-region` would address tiles, so publication cost follows the touched tiles.

Why it cannot be done inside the raster plugin: the pixels are `SemioImageFrame.rgba8: Vec<u8>` of the stdio `SemioImageSnapshot`, which is the asset child's content. Contiguous pixels are read by framework compositing and PNG encoding, `RO/🔲️pixel-source`, `pixel-compute`, `pixel-result`, `🖼️image-copy`, `🚪️io` (bridge, composite, text records), clipboard, reserved import, flatten and mask-from-selection. Several are being edited now. A raster-only tile type beside `SemioImageSnapshot` would have to rebuild the contiguous buffer for those readers, which keeps the full copy and adds a second image representation.

## For the coordinator

Run here: the two TypeScript tests (2 pass, 126 assertions, Bun 1.4.2). Brace balance was checked; Rust names, types and borrows by reading only.

- Compile and test `semio-s-artifact-raster-raster-diff`, the raster mutations crates (including `-mutations-pixels` and its companion tests), raster io (binary and text codec tests), `-raster-host-pixel-pipeline`, `-raster-host`: lib tests (`pixel_work`), `--test stroke_performance`, `--test undo_regions`.
- The `mutate-raster-1` feature (Rust and Python oracle).
- Benchmark: `--test undo_regions dab_commit_and_undo_timing_on_4000_squared --release -- --ignored --nocapture`. It prints commit means, the mean time to apply the stored rows (not what the app's Undo does) and the bytes 10 dabs hold. It uses only public API except the `runs` field in its helpers, so a "before" figure needs `value.runs.len()` removed from `held`.
