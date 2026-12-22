# Tile storage and undo size

Topic `tile-storage`, 2026-12-22. `X` and the ticket folder as in `implementer-brief.md`; `RO` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned`. Nothing was compiled or timed. All sizes below are arithmetic, not measurements.

## Outcome against the request

| Wanted | State |
| --- | --- |
| Undo entry holds only old pixels of what changed | Done for the normal case, as one bounding rectangle (not a tile list). No format change. |
| Commit cost in proportion to touched pixels | **Not done.** Needs the format change below. |
| Unchanged tiles shared between versions | **Not done.** Same reason. |
| Undo and redo restore exact bytes | Tests written, not run (Rust). |
| Users and windows converge on the same bytes and identity | Identity function and forward mutations are unchanged. |

## What was confirmed in source

- Commit path of the running app: `✏️editor/📬️store-preparation` -> `RasterOneItemApply` -> `RO/🧩️mutation-candidate` -> `RasterPixelMutationWork` (`RO/🔲️pixel-publication`) with `RasterPixelResultWork` (`RO/🔲️pixel-result`). History replay uses the same candidate (`📬️store-preparation/🔁️replay`). The synchronous `painted`/`filed` in `🔺️diff/🖌️repaint-canvas` is the reference (leaf `diff`/`inverse`) path, not the live commit. The audit's "synchronous in one path" is therefore not the live cost.
- Identity: asset key `image-<16 hex>` and child id `raster-asset-<16 hex>` are a SHA-256 prefix over all decoded fields, including every pixel byte (`🔑️content-hash`). A commit copies the whole image and hashes it, in grants.
- Sharing: versions share an image only as a whole `Arc<SemioImageSnapshot>`, whose frame is one contiguous `Vec<u8>`.
- Undo, live path: the inverse was `AddLayerAsset(old image)` + `ChangeLayerPixels` + `RemoveLayerAsset(new)`. In memory the old image is an `Arc` alias, not a copy, but history becomes its only owner, so it stays alive: 64,000,000 bytes per entry on 4000x4000. The row serializes with all pixels.
- Undo, reference path: already a sparse `write-pixel-region`. The audit's claim at `inverse-and-absorb:136-138` only concerns whole-asset diffs.
- Sync: the forward mutation is the intent (stroke points and brush). Each replica repaints and derives the same key.

## Changed

- `RO/🔲️pixel-publication/🧱️region-inverse/🦀️.rs` (new): when the replaced image would leave the pool, the inverse is one `WritePixelRegion` with the old samples of the smallest changed rectangle. The scan is limited to the stroke bounds (brush and eraser) or the written rectangle. Masks and other operations scan the whole image. Scan and copy advance at most 32 KiB per step.
- `RO/🔲️pixel-publication/🦀️.rs`: phases `Scan`, `ReserveSamples`, `Samples`, `Region`. `📜️demands/🦀️.rs`: their demands.
- `X/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs` (reference path): `painted` no longer clones the pixel buffer only to overwrite it. `inverse_pixel_region` reads the shared image instead of cloning it.
- Tests: `RO/🧪️tests/undo-regions.rs`, `undo-regions.test.ts`, `🧫️fixtures/undo-regions.json` (generator: ticket `tile-storage-fixture.ts`), `[[test]] undo_regions` in `RO/📦️packages/🦀️rust/Cargo.toml`.

No schema leaf, mutation kind, wire form or document format changed.

## Where the whole image is still kept

The old whole-image rows remain when a region cannot restore the exact document:

- the replaced asset is not filed under its own content (`create_raster_id` keys from `🚪️io/🧩️composite-and-media`, example ids, `add-layer-asset` with a chosen id). This costs one full image on the first edit of such a layer; later edits are content keyed. Fixing it means filing imports under their content key, in `🚪️io` and `🎞️reserved-import` (owned by others);
- `transform-image` (the extent changes);
- the painted result equals an image already in the pool;
- a first image on an empty layer or mask (the old rows hold no pixels there).

A shared old image keeps the old two rows, which hold no pixels.

A rectangle is not a tile list: a thin diagonal stroke across the layer holds up to the whole layer. More rectangles would be worse today, because each `write-pixel-region` row copies and hashes the whole image again on undo.

## Behavior difference to review

The old rows carried `expected_image_key`, so undoing after someone else had edited the same layer was refused. `write-pixel-region` has no such guard: it restores the old pixels inside the rectangle and keeps later edits outside it. Replicas applying the same rows still converge. This now matches the leaf's declared inverse.

## Costs added

One compare over the search window per commit, then one copy of the changed rectangle. For a mask stroke or a filter the window is the whole image (about 2000 extra steps on 4000x4000, if the store grants 32 KiB per step). Undo is now a pixel publication (copy and hash of the whole image) instead of re-attaching a held image, so **expect undo to be slower**. Measure it.

## Design for real tile storage (not implemented)

1. Image payload: 256x256 tiles, each an `Arc<[u8]>` with its SHA-256. A new version clones the tile table and replaces touched tiles only.
2. Identity: SHA-256 over the header fields plus the tile digests in row order. A commit then hashes touched tiles plus 32 bytes per tile (244 tiles at 4000x4000).
3. Document format: **every asset key and child id changes**. Content hash in Rust and TypeScript, io text/binary/sqlite, all fixtures.
4. Mutations: a `write-pixel-tiles` row carrying several tiles, applied in one publication, so undo and redo cost follows the tiles.

Why it cannot be done inside the raster plugin: the pixels are `SemioImageFrame.rgba8: Vec<u8>` of the stdio `SemioImageSnapshot`, which is the asset child's content. Contiguous pixels are read by framework compositing and PNG encoding, `RO/🔲️pixel-source`, `pixel-compute`, `pixel-result`, `🖼️image-copy`, `🚪️io` (bridge, composite, text records), clipboard, reserved import, flatten and mask-from-selection. Several are being edited now. A raster-only tile type beside `SemioImageSnapshot` would have to rebuild the contiguous buffer for those readers, which keeps the full copy and adds a second image representation.

## For the coordinator

Nothing below was run except the TypeScript test (1 pass, 73 assertions, Bun 1.4.2). Brace balance was checked; names and signatures were checked by reading.

- Compile and test `semio-s-artifact-raster-raster-diff`, `-raster-host-pixel-pipeline`, `-raster-host`: lib tests (`pixel_work`), `--test stroke_performance`, `--test undo_regions`.
- Also the `paint-stroke` and `write-pixel-region` mutation tests (reference inverse code changed).
- Benchmark: `--test undo_regions dab_commit_and_undo_timing_on_4000_squared --release -- --ignored --nocapture`. It prints commit and undo means and the old pixel bytes held by 10 dabs. The file uses only public API, so it also runs against the previous `pixel-publication` for the "before" figure (there `undo_held_bytes` should be 10 x 64,000,000; that is a prediction).
