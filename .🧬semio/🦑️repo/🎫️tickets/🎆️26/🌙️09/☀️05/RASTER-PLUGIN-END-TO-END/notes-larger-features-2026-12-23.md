# Raster: five larger features (2026-12-23, for a later decision)

Nothing implemented. Sizes are a judgement from reading the code, on the audit's scale (S under half a day of agent work, M one to two days, L more). No new runtime dependency is assumed anywhere (CLAUDE.md): each format or algorithm is our own code, with a third-party library only as a test oracle.

Abbreviations: `pixels/` = `🧰️framework/🔨️modules/🔲️pixels/`, `RX` = raster `✳️any` subset, `E` = `RX/✏️editor`.

## Limits that all five meet

| Limit | Value | Where |
|---|---|---|
| Image side / pixels for editing and decode | 16 384 / 16 Mi | `pixels/🖼️image/📜️contract`, `📥️decode` (`EncodedDecodeLimits`) |
| Imported file | 16 MiB | `E/🎮️commands/📥️import-png` (`MAX_FILE_BYTES`) |
| One edit / one document archive | 64 MiB / 80 MiB | `📡️replication/🆔️ids` (`EDIT_MAXIMUM_BYTES`), `📡️spr/🧵️channel/📦️archive` |
| Pixel format | RGBA8 only (`RasterImage`, `SemioImageFrame.rgba8`, 128 px tiles of 64 KiB blobs) | `pixels/🧱️tiles` |

The switch to tiled document storage (`tiles-switch-part-{a,b,c}.patch`) and the second wave are still unapplied. Anything that adds a layer field or a pixel format should come after both.

## PSD and layered formats

**Effort: L** for useful import; export is a second L.

**Depends on:** there is no PSD codec (`✏️s/🔌️plugins/🗄️stdio` has none); it would be a new stdio artifact plus a raster import leaf. The layer tree already has pixel layers, groups, masks, opacity, clipping and blend modes (`RX/🧬️schema/📐️layer-model`, 16 modes; PSD has more, so some need mapping or new formulas in `pixels/🧩️compositing`). Decompression is partly there: `pixels/🗜️deflate`, PackBits inside `pixels/🗂️tiff`. Binding limits: a layered file easily passes the 16 MiB file cap, and many layers pass the 64 MiB edit cap, so import needs tiled storage and several edits or an archive-style path. CMYK and 16-bit PSDs depend on the two sections below. PSD text and vector data do not map to our `content` and would arrive as pixels.

**Smallest useful version:** import only, 8-bit RGB PSD (not PSB): pixel layers, groups, names, visibility, opacity, offsets, the 16 known blend modes, raster masks, clipping. Everything else (adjustment layers, effects, text, smart objects) takes the layer's stored pixels or is skipped, with a list shown to the user before the import is committed. Oracle: `ag-psd` or `psd-tools` in tests. Also worth naming: OpenRaster (`.ora`) is a zip of PNGs and far smaller (M) using `🎒️zip` and the PNG codec, but few commercial editors use it.

## Content-aware fill

**Effort: L.** The algorithm is moderate; speed, progress and quality are the work.

**Depends on:** input is the pixel selection (`RX/🧬️schema/🎯️selection`, with coverage) and the layer's pixels; output is one pixel edit. `pixels/🎛️adjust/🩹️heal` only matches tone around a given source and does not search for one. Needs a patch-match search written by us, run as a bounded, cancellable job with a visible preview. The history here replays parameters: a fill must be deterministic across native and wasm (fixed seed, integer arithmetic, as `pixels/🎛️adjust/🧮️fixed` does), or else store its result pixels in the edit, which counts against the 64 MiB cap. Replaying after someone else's earlier edit changes the result; storing pixels avoids that. A neural model is ruled out: it is a runtime dependency or a remote service.

**Smallest useful version:** "Fill selection from surroundings" for one pixel layer, selection up to about 512 × 512, deterministic multi-scale patch match, preview, accept or cancel, result stored as pixels. Before that, an M step: a diffusion fill (smooth interpolation from the border), good only for small blemishes and flat backgrounds; name it honestly, it is not content-aware.

## Pen / path tool

**Effort: M** for selections and shapes; L for editable paths with full parity.

**Depends on:** `RasterShape` has rectangle, rounded rectangle, ellipse, line and polygon (3 to 1024 points), no curves (`RX/🧬️schema/🔤️content`). Neither `RX/🖼️content-render` nor `pixels/🖊️coverage` handles Bézier segments. Curve code exists elsewhere and should be read before writing more (draw plugin SVG path import, `🧰️framework/🔨️modules/📐️geometry`); I did not check that it is reusable. A new shape kind touches the schema in every language, the DSL, binary and SQLite codecs, both renderers, and both canvas hosts (React `🖌️Paint2dHost`, wgpu `🖌️paint2d`) for anchor and handle dragging. Accessibility: anchors need keyboard moving, as the gradient and curve plot already offer. Selections accept at most 4096 lasso points, enough for a flattened path.

**Smallest useful version:** a pen tool that places corner and smooth anchors, drags handles, closes the path and turns it into a pixel selection (flattened to a polygon, no schema change to the document). Second step: a `path` shape kind, editable, with fill and stroke.

## ICC colour profiles

**Effort:** M for the next step; L for real colour management.

**Depends on:** more exists than the first audit said. `pixels/🌈️colour` reads the embedded profile of PNG, JPEG, TIFF and WebP (up to 4 MiB) and converts to sRGB with its own code; CMYK, Lab and lookup-table profiles are refused. The second-wave patch mounts it on import (`E/🎞️reserved-import/🪜️base64/🎨️colour`, `RX/🚪️io/🧩️composite-and-media`); it is not live. Composite output sets `icc = None`, all compositing, filters and both canvases assume sRGB, and the clipboard and export writers would each need to carry a profile.

**Smallest useful version:** (1) apply the patch, so wide-gamut photos keep their colours on import (S once the patch builds); (2) write an sRGB profile or `sRGB` chunk on PNG, JPEG and TIFF export and say at import that the file was converted (S to M). Not worth it before 16-bit: keeping a Display P3 working space, which clips or bands in 8 bits without care. CMYK output is a separate L with lookup tables and rendering intents.

## More than 8 bits per channel

**Effort: L, the largest of the five.**

**Depends on:** RGBA8 is assumed throughout: in `pixels/` and `RX` alone, `rgba8` appears in 38 Rust files (97 mentions, tests excluded), and many kernels use `Vec<u8>` without that name. Affected: `RasterImage`, `SemioImageSnapshot` (has a `bit_depth` field, but frames are `rgba8`), tiles (a 128 px tile at 16 bits is 128 KiB, over the 65 536-byte blob limit), materialization and content hashes, compositing and every filter, brush and retouch kernels, TypeScript twins, wgpu textures and the browser canvas (which shows 8 bits), PNG/TIFF encoders, clipboard. Memory doubles: 16 Mi pixels become 128 MiB per layer, above the 64 MiB edit cap. Today 16-bit TIFF and PNG are reduced to 8 bits (rounded correctly by `pixels/🌈️colour`).

**Smallest useful version:** none is cheap. The least is a fixed "16-bit source, 8-bit editing" promise made visible: tell the user at import that depth was reduced (S). The first real version: 16-bit integer layers with exposure, levels and curves computed at 16 bits and 16-bit PNG/TIFF export, painting and retouch disabled on those layers. That still needs the tile, hash and compositor work, so it is L. Decide the pixel format before the tile format has stored documents; in this greenfield repo there is no migration to write, but every fixture changes by hand.

## Suggested order

1. ICC steps 1 and 2 (small, mostly written). 2. Pen tool as selection (self-contained). 3. PSD import (after tiles). 4. Content-aware fill. 5. More than 8 bits, unless photography is a goal; then decide it first, because it changes what 3 and 4 are built on.
