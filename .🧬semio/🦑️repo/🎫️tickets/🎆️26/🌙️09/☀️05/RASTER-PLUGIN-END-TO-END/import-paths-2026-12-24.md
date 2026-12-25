# Import paths of the raster editor (r6, 2026-12-24)

Rust is not compiled and its tests are not run. `X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Paths

| Path | Makes | Outcome |
| --- | --- | --- |
| `importPngFile` (file picker, file drop) | decoded pixels | already tiles (`ImageStoreJob`, metadata from the file head) |
| `image:in` (media port; shooting `photos:out`, draw `vector:out` through the run converter) | same decoder | already tiles |
| Clipboard paste | decoded pixels | already tiles |
| Text, shape, resize, transform, mask from selection, flatten, merge | made pixels | already tiles (`BlobTraffic::store`) |
| Example documents, `setActiveExample` | inline emblem | tiles before the load, now through `DocumentImageStoreJob` |
| PNG, JPEG, BMP, GIF, TIFF, SVG deserializers (also the composer in `🎹️derived-composition-and-registry`) | inline document | stored when the editor opens it (below) |
| DWG deserializer (`raster_document_from_dwg_drawing`, `mint_raster_asset_child`) | inline document | stored when the editor opens it |
| Image hub (`image_to_raster`, `ImageIntoRaster`) | inline document | stored when the editor opens it |
| JSON, DSL, pack, SQLite document codecs | carry what the document holds | unchanged; an inline image they carry is stored on open |
| `raster_image_layer_and_asset` | a decoded image and a layer, no document | only tests call it; unchanged |
| `raster.asset` draft preview (`asset_from_pixels`) | preview pixels | never enters the document |
| `AppSurface::import_media` | refuses | `image:in` goes through the reserved job |
| Other plugins | none found that call the raster import API or `AddLayerAsset` | searched by crate name, `s.raster.raster`, `add-layer-asset`; they reach raster through `image:in` |

## Pure codecs: how they reach tiles

The conversion graph is pure and the plugin has no hook between it and the store, so the images are stored when the editor opens the document:

- `pending_effects` (`✏️editor/🖥️app`): a document with a convertible inline image dispatches `storeImageTiles` once per revision instead of `loadImageTiles`.
- `storeImageTiles` runs `StoreDocumentWork` (`🎮️commands/🎬️set-active-example/🧵️work`): `DocumentImageStoreJob` (`✏️editor/🪄️image-store/📚️document`) stores the images through `ImageStoreJob`, then one `SetLayerImage` per layer and mask that shows one is emitted. No reload: history and other edits stay. Progress and cancel as for every retained work.
- `SetLayerImage` with `replaced == image` and a `removedAssetId` (`converts()`) applies only while the target still shows the removed asset, and takes the current display extent. So a second editor's or a late conversion is a warned no-op. Its inverse from an inline image restates the stored image (same picture) and is a no-op once the target shows something else.
- Same pixels give the same tiles, asset key and child id, so two editors state the same edits.
- A failed store is retried after 0.5 s and 2 s; then an EN/DE notice names "Store Image Tiles" / "Bildkacheln speichern".
- `ImageTilesWork::<false>` is no longer mounted. The type still exists.

## Metadata from file deserializers

PNG, JPEG, BMP, GIF and TIFF run the head reader of `…-raster-asset-metadata` (`keep_file_metadata`). Resolution and source profile name travel in the decoded image's text entry `AssetMetadata::CARRIED_KEY` and become asset metadata when stored. The file name is not kept: `deserialize_bytes` is given bytes only.

## Limits

- A locked layer keeps its inline image until it is unlocked (the unlock changes the revision, which dispatches again).
- An ICC profile is not applied to the pixels by the pure deserializers (the editor's own decoder does).
- A converted document stays inline until an editor opens it. A never-opened document that is exported through the image hub carries the `semio:asset-metadata` text entry.
- Inline images that no layer or mask shows stay as they are.
- The `converts()` rule is in Rust only; no TypeScript twin of it was added.

## Law

`X/🧬️schema/🧪️tests/🚷️inline-images`: fixture lists every file that names a constructor of an inline image, with the count and how it reaches tiles; the editor app must name the publisher. `🚪️asset-door` lists the new carrier. These and the `tile-history` and `tile-edits` TypeScript tests pass with bun (16 tests).

## Rust tests (not run)

- `✏️editor/🪄️image-store/📚️document/🧪️tests`: stored tiles read back as the pixels `image` decodes; a held store publishes nothing; two openings give equal tiles and edits; locked layer; bounded retries.
- `🧬️mutations/🎞️set-layer-image/🧪️tests` (mounted in the pixel mutation companion): second store is a no-op; late store and undo leave newer pixels alone.

## Crates (bytes / files / lines)

editor 261017 / 23 / 3313; image-store 43672 / 7 / 942; editor-commands 196123 / 16 / 2174; commands-2 93484 / 32 / 1424; image-tiles 40729 / 6 / 880; io-media-bridge 79563 / 8 / 861; mutations-pixels 142214 / 23 / 2603; mutations-pixels-tests 123995 / 15 / 2022; asset-metadata 21492 / 4 / 460. No new crate. commands-2 depends on image-store now; Cargo lock not refreshed.

## Addition: nothing on the way of a brush stroke puts a whole image together

- `asset_pixels` and `asset_carried` assemble the whole image of a tiled asset. `🪄️image-store/🫴️whole` asked with them; it uses `asset_arrived` now.
- The inspector's histograms assembled it after every stroke; a tiled image now gives the samples of its overview (`panels::document::with_overview`), so the histogram of a tiled image is approximate.
- Left as it is: the filter draft preview (only while a whole-layer filter draft is set).
- `held_bytes` counts inline images only, without assembling anything, and `admit_resize` admits a tiled layer. Tests (not run): two tiled 4000×3000 images resize and are admitted; the example switches with one open.
- The stroke command itself reads extents only.
- `…-raster-tile-delivery`: in `📋️build-owners.json` already; added to the artifact package script. `TileDelivery::assembled()` added for the test.
- Mounted test `🧪️tests/🔬️unit/🧩️changed-tiles` (not run): a stroke over four tiles of 4000×4000 counts blobs read by the stroke and by the load, the tiles not shared with the previous image, and images assembled.
