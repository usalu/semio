# 🧱️ Tile switch part C: io, import, copy (2026-12-23)

Patch: `tiles-switch-part-c.patch` (38 files), applies after stage two without reject (checked on a second fresh copy).
**No Rust was compiled.** `rustfmt` parses the changed files. `X` as in the parts brief.

## Blocker found: stage patches no longer match the live framework

`protocol::ImageReference` has no `line` / `parse` any more (live `📡️replication/🎮️mutation/🖼️image-reference/🦀️.rs` is the struct
alone; the lines are `StoredReference::line` / `parse` in `🧱️byte-reference`, 2026-12-23 15:39). Callers of the old pair:
S1 / stage one raster code (`🧬️schema/🖼️asset-pixels`, `🧱️tile-value`) and the framework's own
`🏪️store/🔄️sync/🫧️blob-transfer/🦀️.rs`. Neither compiles until this is settled. Not changed here (not part C's files).
The new test of part C is written against `StoredReference`.

## Changed by part A's author (20:36)

`tiles-switch-part-c.patch` lost its two hunks on `🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (`raster_asset(.., &InlineAssets)` in two tests). Part A replaced those tests; nothing there calls `raster_asset` any more. Nothing else changed.

## Written

- New crate `semio-s-artifact-raster-raster-io-tile-import` (`X/🚪️io/🧱️tile-import`, registered in the raster workspace,
  lock, `📋️build-owners.json`, package script). `TileImport::{png, pixels}`, `step(units)`, `progress`, `next_blob` /
  `stored`, `result`.
  - PNG is read row by row; one tile row (128 rows) is held besides the file and the tile blobs. A pixel buffer of
    another decoder is given up from the bottom (`split_off`) as tiles are made.
  - Nothing is handed to the store before the whole file decoded and its checksums passed. Blobs go children first,
    root last. The reference is answered only after the last `stored`.
  - Cancel is dropping the value. Interlaced PNG is refused (`Interlaced`); limits are `validate_extent`.
  - No framework change: `TileWriter::over` per tile row gives the same canonical tree as `EncodeJob`.
- Readers take an `AssetSource`: `raster_composite_job` / `_image`, `RasterStackPreparation::{new, from_layers, advance}`,
  the retained preparation's and `RasterCompositeWork`'s `advance`, `raster_asset`, `raster_document_json_to_svg`.
  Serializers and editor callers pass `InlineAssets`, which also reads tile pixels that have arrived.

## How each copy path carries the tiles

| Path | Ensured by | Test |
| --- | --- | --- |
| duplicate in memory | the child's clone keeps the tile asset | `🚪️io/🧪️tests/🔬️unit`, `a_tile_backed_document_composites_…` |
| snapshot codecs (record, paged, binary) | `tiles` field (S1) | S1's tests |
| SQLite snapshot | column `raster_asset.tiles`, written and read (checked by reading) | stage one; TS passes |
| folder copy, archive | roots of `snapshot_image_references` + `BlobFolder::secure` | `tile-import`, `a_document_copy_carries_…` |
| clipboard | carries pixels, never a reference; refused while pending | `📋️clipboard/🖼️source/🧪️tests` |
| export (png, jpg, bmp, gif, tiff, svg) | composites pixels; pending refuses with `raster.asset.pending` | composite law |

**Archive export is not complete.** `LocalDocumentArchive.references` is a list now, but no host fills it and no framework
door asks an artifact for `snapshot_image_references`. An image named only by a snapshot (no logged mutation) is not
secured. The test proves the roots are sufficient, not that anybody passes them.

## Tests

- TypeScript, run: tile import fixture 9 pass (`sharp` writes and decodes the pictures, `@noble/hashes` addresses an
  independently built tree), asset door and SQLite twin pass (24 in three files).
- Fixture sizes: 1×1, 128², 129², 1500², 4032×3024, transparency across two blocks, wholly transparent, 16-bit,
  interlaced.
- Rust, not compiled, not run: import laws (same tree as `EncodeJob` and as the fixture, held bytes, cancel cuts, damaged
  and oversized files, copy), composite tile equals inline equals pattern up to 4032×3024, clipboard. The 12 MP laws may
  be slow in a debug build.
- Export of documents without tiles: only the source argument is new; no new export-bytes test.
- Size check: nothing over. `editor-commands` lib-test keeps **634** bytes (686 before).

## Not done

- **A 12 MP photo is still refused at import.** The engine is not wired: the reference form of `AddLayerAsset` is part A's,
  the command, the blob writes through `BlobTransfer`, progress, cancel, EN/DE texts and the budget (`image-storage`) are
  part D's. Until then nothing reaches `TileImport` from the app.
- `🎞️scene-projection` (raster-colour): `assets_json_from_document` takes no `AssetSource`; its pending entry is there.
- Clipboard source and the panels still read through `InlineAssets`.

## For the wiring (part D) and others

- JPEG, GIF, BMP, TIFF, WebP and interlaced PNG: decode with the existing ingress, then `TileImport::pixels`.
- Tiles hold pixels only: PNG text chunks, which inline import keeps as metadata, are dropped.
- raster-colour: `🎨️colour` of the import ingress is not mounted in this tree. Once it converts profiles,
  `TileImport::png` needs the same conversion per row.
- A cancel while blobs are being stored leaves some in the per-user guest staging folder. No root is among them and no
  document folder receives them, but nothing sweeps that folder and the blob port has no delete (framework).
- Import failures are `TileImportError`; map to the existing fault codes (`Decode` → `raster.import.png`).
