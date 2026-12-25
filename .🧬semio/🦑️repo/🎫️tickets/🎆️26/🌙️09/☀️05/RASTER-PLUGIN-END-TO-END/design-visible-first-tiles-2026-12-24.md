# 🧭️ Visible-first tile loading (2026-12-24, in `/private/tmp/r6`; no Rust compiled)

`H` = raster `🔨️modules/🏠️host/🧰️owned`, `X` = `…/🪆️subsets/✳️any`. The document format does not change.

## Where the order was decided

Part D's note does not say; the code does. `ImageSettlement::next` took the **smallest image** (`H/🧱️resident-tiles`), each image was decoded by one whole-image `ReadJob` (tree order), and `ImageTileJob::step` fetched `ResidentTiles::wanted()` in **hash order**. None of this is in the files the painting work owns, so it is changed directly.

## Order (implemented)

1. Tiles the view shows, of visible layers; nearest the view centre first, across images.
2. The rest of visible layers, image by image (nearest image first).
3. Hidden layers and disabled masks, the same way.

- `H/🧱️resident-tiles/🧭️load-order` (Rust + TypeScript twin, one fixture): pure; places are the paint host's matrices, so turned and scaled layers count right. An image used twice takes its most urgent place.
- `ImageSettlement::focus(order)` reads one tile per `ReadJob` in that order; `wanted(resident, skip)` names the blob the earliest tile waits for. Tiles already read stay, so a pan or zoom only reorders the rest.
- `X/✏️editor/🫙️image-tiles/🗺️placements` derives the places from the snapshot; the composite window publishes `focus_images(instance, rectangle)` from its camera and size; the load job re-plans when that changes.
- Background, progress, cancel: the same retained job (`ImageState::Loading { completed, total }` now counts tiles).
- A fetch the host cannot answer marks the asset `missing`, bad bytes `damaged` (`asset_fault`); the scene lane writes `"state"`, the paint host shows it (EN, DE).

## Partial images (implemented; Rust not compiled)

- The load job reads one tile at a time and encodes it as PNG. A pass ends when 16 are together, or when the last shown or demanded tile is among them; it delivers one batch per image to the asset (`RasterTileAsset::deliver`, append-only), asks for the paint surfaces only (`UiDirtyScope::Partial`: composite, navigator) and runs again after 16 ms. The job itself is held between passes, so nothing is read twice.
- `asset_pieces` is for display only: `asset_pixels` still refuses until the image is whole.
- Lane: `{digest, mime, width, height, pieces: [content refs] | batches: [text], holes?, pending?, state?}`; a batch is `"x,y,width,height,png;…"`. A tiled image keeps this form once whole, so it is never sent as one PNG.
- Both hosts draw a batch once into a picture that starts hatched; a layer or mask whose mask is not whole is not drawn at all. Damaged tiles stay hatched and are named where they lie (React; wgpu shows the hatching without words). Editing overlays read a whole tiled image by putting its pieces together.
- A damaged tile no longer fails the other tiles of its image.

**Host patch**: `tiles-partial-images-host-on-l1-split.patch` (surface-paint upload and wasm session, wgpu paint content and engine canvas; dry run clean, **not compiled**). The TypeScript in r6 calls `beginRasterImageCanvasKey` and `uploadRasterImagePieceKey`, which exist only with this patch.

Limits of this form:
- A batch's content is one reference, so after an edit the unchanged tiles of the new image are sent again (as tiles).
- The lane lists every batch of every image on each render (about 64 references per 4000×4000 image).
- Each drawn piece invalidates the whole composite; only the transport is limited to what is new.

## Reduced levels

`H/🧱️resident-tiles/🔎️reduced`, keyed by tile digest, filled as tiles are read, 8 MiB. `node_tiles` in `🧱️tiles` (Rust and TypeScript) now gives each tile's place and digest before it is fetched; where the cache has that digest, the reduced picture is sent first and replaced by the tile. The cache lives with the held job, in memory only, so it helps with repeated content and reloads in one session. **Not wired:** panel thumbnails and zoomed-out transport (both still use whole tiles).

## Numbers (fixture: 4000×4000, 20 layers, 15 visible, 800×600)

| | tiles |
| --- | --- |
| in all | 20,480 |
| before the first complete picture | 525 (35 per visible layer), in 33 batches |
| brought to the front by a 1,600 px pan | 525 new |

These are the planner and the TypeScript host with a stand-in guest; the Rust job has not run.
