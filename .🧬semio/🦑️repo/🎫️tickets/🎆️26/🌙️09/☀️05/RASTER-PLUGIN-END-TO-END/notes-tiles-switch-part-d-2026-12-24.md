# 🪄️ Tile switch part D: editor (2026-12-24, partial)

`tiles-switch-part-d.patch`: the authoring core and opening. **Painting commits, import and the other pixel commands are not switched.** No Rust is compiled.

## Basis

- `r5` does not take the tile stack: step D 8 rejected hunks, stage one 5, stage two 1, part A 35, part C 4, local edit limit 1, refusal 64, document references 10, part B 6 (`landing-order-2026-12-23.md`, rows 9b–9d: the authors re-cut on the wave). The patch was written on `r5` with what applied.
- Its dry run on the live stack of 05:5x (stage `all` plus part B) is clean. That stack is itself incomplete now: `tiles-switch-part-c.patch` rejects on live.
- Re-cut it with A, B and C after the second wave.

## In the patch

- `H/🪄️edit-author` (`EditAuthor`): intents in, one `RasterWitness` per intent out, only the touched tiles computed, `ResidentTiles::take_made` is what must be stored before the mutation is emitted. A missing tile is named, never read as empty.
- `X/✏️editor/🫙️image-tiles`: the load job drives `ImageSettlement` over every tile-backed asset, fetches what it asks for through the blob port and publishes the image states. Unsettled values now load too. A tree that does not match its child id no longer aborts the pass; that image is marked damaged.

## Tests

| Law | Covers | State |
| --- | --- | --- |
| `edit-author` TypeScript (`sharp`) | the 4000×4000 expected pixels, the rectangle lies in one tile | passes |
| `edit-author` Rust, one tile | 4000×4000, at most 6 blobs read and 6 made, pixels equal `sharp`, the witness settles | not compiled |
| `edit-author` Rust, missing tile | named, nothing stated | not compiled |
| `image-tiles` Rust | stored root brings pixels; wrong tree stays out; existing store, cancel, missed laws | not compiled |

## Places found (`X/✏️editor`, lines at `r5`)

| Place | Does today | Now |
| --- | --- | --- |
| `🫙️image-tiles` (job, work) | loads stored roots only | **switched** (load); store of inline images unchanged |
| `📤️export`, `📤️export-formats`, `-png`, `-jpeg` | composite through `InlineAssets` (part C) | no change: arrived tile pixels are read, else refused as pending |
| `📋️clipboard/🖼️source` | carries pixels | no change (part C): refused while pending |
| `🖌️paint-stroke/🧵️work` | emits a stroke without witness; previews with `RasterPreviewSeed` | open |
| `🖼️pixel-edit` | reads through `RasterPixelSourceWork`, emits fill, filter, gradient, retouch, transform | open (reading works on arrived pixels) |
| `🎯️select-pixels`, `🫥️select-opaque-pixels` | read pixels, emit no image | reading works on arrived pixels; a selection above 512 runs needs a stored mask (open) |
| `🎭️mask-from-selection` | builds an inline mask image | open |
| `🫳️transform-selection` | reads and writes a region | open |
| `🖼️resize-image` | builds a resized inline image | open |
| `🥞️flatten-layers`, merge | composite into a new inline image | open |
| `🔤️layer-content`, text and shape | rasterize into an inline image | open |
| `🎞️reserved-import` (and `📏️image-storage`) | decodes and attaches inline; budget for inline bytes | open (`TileImport` of part C is ready) |
| `📋️clipboard/📌️paste` | attaches inline pixels | open |
| `🎬️set-active-example` | loads example documents with inline images | open |
| `🫧️draft-preview`, `📌️panels/🔍️inspection` | read asset state for display | open: show `image_state_texts` |
| `🧵️retained-commands` | retires the image payloads | follows the commands above |
| React `Paint2dHost`, wgpu `paint2d` | show the content images the guest publishes and draw live previews | they read no asset content that this switch changes; they need the waiting and damaged state in the scene entry (colour) |

## Why painting is not in

- A commit needs: intent per part (`intent_over` for a split stroke), `EditAuthor`, the blobs stored, then the witness in the leaf. The stroke's work is a 30-stage retained machine; the stages, their grant quotes and the close path all change.
- `editor-commands` has 735 bytes left in its test target. The stroke work cannot grow there.
- The blob writer lives in `image-tiles`, which sits above `editor-commands`. So first: move the stroke work (and the other pixel commands) into their own crates above `image-tiles`, then add one shared `TileCommit` (author, then write). That is a crate move plus a state machine change, and it should be written where it can be compiled.

## Unsure until it compiles

- Whether a tile write on 4000×4000 reads and makes at most 6 blobs (tree depth and the writer's reads).
- `ImageTileJob::step`: the grant accounting of the new settlement turns counts one item and one fuel per turn, although a turn may allocate a whole image buffer.
- `ResidentTiles` lives per load job; a second pass fetches the blobs again.
- The raster lock has no entry for the image tile command crates until cargo writes it.
