# 📐️ Importing 50 MP and more in l3 (raster-colour, 2026-12-24)

By reading `/private/tmp/l3`. Nothing built, run or measured: every MB below is arithmetic on buffer sizes read in the source.

## Verdict
16 MiPx is a chosen number. Raising it alone does not work: the guest is capped at 512 MiB (`.cargo/config.toml:47` `--max-memory=536870912`, host `🖥️host/🔧️engine` `max_memory_bytes`), and today a 50 MP JPEG needs 0.6–1.2 GB. The decoders have to hand out rows. The tile side already accepts rows (`🚪️io/🧱️tile-import`: `TileRows`, `TileImport::rows`, `TileImport::png`, holds one 128 px row band); PSD and ORA use it. PNG/JPEG import does not: `PngIngress` builds a whole `RasterImage`, then `ImageStoreJob::new` → `TileImport::pixels`. So this is a design, not a patch.

## Where the limit takes effect
| Where | Value | Kind |
| --- | --- | --- |
| `🖼️image/📜️contract` `MAX_IMAGE_PIXELS`, `MAX_IMAGE_SIDE` (and TS `✍️editing/🟦️.ts`) | 16 Mi / 16384 | chosen; side matches browser and GPU limits |
| `🎞️reserved-import/🪜️base64` PNG, JPEG, GIF jobs (`max_pixels`), refusal text | 16 Mi | chosen |
| `📥️import-png` `MAX_FILE_BYTES` (picker and base64) | 16 MiB | chosen; **many 50 MP JPEGs are larger**. Decoder already takes 64 MiB (`MAXIMUM_ENCODED_BYTES`) |
| `🖼️image/📥️decode` `EncodedDecodeLimits::MAXIMUM` + JSON schema | 16 Mi, 64 MiB | chosen |
| JPEG decoder `MAXIMUM_JPEG_PIXELS`, `MAXIMUM_JPEG_WORKING_BYTES`; import passes 512 MiB | 64 Mi, 1.5 GiB | chosen |
| GIF decode `1..=16777216`, encoder `GIF_MAXIMUM_PIXELS` | 16 Mi | chosen (animation: keep) |
| PSD / ORA `*_LAYER_LIMIT` | 16384, 16 Mi | chosen |
| Tiles `MAXIMUM_PIXELS`, resample, tiled flood (and TS) | 64 Mi | chosen format limit; 50 MP fits (64 Mi = 8192²), 100 MP does not |
| Document canvas `MAX_CONTENT_PIXELS` (`🧬️schema/🔤️content`, `🖼️content-render`, TS), extent 16384 | 16 Mi | chosen; **a 50 MP canvas is `canvas-too-large` today** |
| Selection coverage builder `16_777_216`, selection edit `MAX_IMAGE_PIXELS`, mask size in `change-layer-mask`, mutation JSON schema maxima | 16 Mi | chosen (selection memory is 1–4 B/px) |
| `📤️png-encoding-core::decode_png`, `🗺️surface/🎨️paint/📥️image-upload` | 16 Mi | chosen; whole-image paths |
| `🧵️retained-commands` `*_OUTPUT_BYTES` (`16_777_216*64`, `*4*4`) | budgets computed from 16 Mi | chosen; raising the constant inflates the reservations, they must follow the document instead |
| `🖌️Paint2dHost/✍️editing/🟦️.ts(x)` `16777216`; document and layer canvases at full size | 16 Mi | chosen; canvas itself is real: about 268 MP in Chrome, less in Firefox, 16.7 MP on iOS Safari; 4 B/px per canvas |
| wgpu `pending-raster` codec `MAX_PIXELS` 256 Ki | | chosen, native host only |
| GPU texture side 8192/16384 | | real, native wgpu only (web draws with Canvas2D). 8688 > 8192, so native must draw tiles; not checked |
| `u32` / address space | | `W×H×4` passes `u32` only above 1.07 Gpx; side 16384 keeps it below. wasm32 real ceiling 4 GiB; ours 512 MiB (chosen) |
Undo stores tile references, not pixels: not limited by this (from the tile design; history path not reread). Export composites in bands. No thumbnail step seen in the import path.

## Peak memory today
Guest, MB (10⁶), file included (assumed 10 / 20 / 40 MB). JPEG keeps `[i32; 64]` per block (4 B per sample), a full sample plane (1 B) and the RGBA output (4 B/px): 4:2:0 = 11.5 B/px, 4:2:2 = 14, 4:4:4 = 19, grey 9. Baseline and progressive are the same, since both keep all coefficients. Assumed: coefficients are still held when the output is allocated.

| | 24 MP | 50 MP (8688×5792) | 100 MP |
| --- | --- | --- | --- |
| JPEG 4:2:0 | 286 | 599 | 1190 |
| JPEG 4:2:2 | 346 | 725 | 1440 |
| JPEG 4:4:4 | 466 | 976 | 1940 |
| EXIF rotated: add a second RGBA copy | +96 | +201 | +400 |
| PNG (no coefficients): 4 B/px + file | 106 | 221 | 440 |

Colour conversion is in place (`convert_colour`): +0 beside the transform tables. The base64 string of the file (1.33 × file) exists beside the bytes during arrival. Then `TileImport::pixels` moves the picture out band by band (+4.4 MB). 512 MiB = 537 MB, minus what module and document already use.

## Target
1. **Rows.** Baseline JPEG (nearly all cameras and phones): decode one MCU row, convert colour, hand rows to `TileImport::rows`. Peak ≈ file + 5 MB. Non-interlaced PNG: the same through the scanline inflater. Interlaced PNG, BMP, TIFF, WebP, GIF keep the whole-image path under the admission formula.
2. **Progressive JPEG** keeps coefficients: store `i16` (enough for 8-bit JPEG) and drop the full sample plane: 3 / 4 / 6 B/px = 151 / 201 / 302 MB at 50 MP, fits 512 MiB.
3. **Rotation**: write tiles as stored, then an exact tile-wise 90°/flip job (holds one tile row). Never two whole copies.
4. **Admission from the header**, before any pixel buffer: `need = 2.34×file + path_bytes(format, sampling, progressive, rotated, w, h)`; `available = guest_maximum − linear_memory − 64 MiB reserve`. Refuse with both numbers (EN/DE). wasm memory never shrinks, so after one large import `memory.size` overstates use: a counting allocator gives live bytes; until then use `memory.size` (refuses too early, never crashes).
5. **Separate limits**: format (side 16384, 64 Mi pixels, constant, same on every replica so documents open everywhere), canvas (= format), import admission (measured, per device; only the importer decides, replay never does).
6. Keep the 512 MiB guest maximum. Rows make raising it unnecessary.

## Steps, in order
| # | Step | Size (estimate) | Risk |
| --- | --- | --- | --- |
| 1 | Admission function, Rust + TS, fixtures; refusal texts | ~6 files, 200 lines | low |
| 2 | PNG through rows (colour, metadata, 16-bit notice kept per row) | ~4 files, 250 lines | medium |
| 3 | Baseline JPEG emits MCU rows | decoder, 600–900 lines | high: paged, grant-funded state machine |
| 4 | Progressive: `i16`, no sample plane | ~200 lines | medium |
| 5 | Tile-wise orientation job | ~250 lines | medium |
| 6 | Raise file (64 MiB), canvas, selection, PSD/ORA limits to the format limit; budgets follow the document | ~30 files | medium, wide |
| 7 | Renderer: viewport-sized canvases with reduced levels instead of document-sized ones | own design (renderer not read for this) | high |

Until step 3 no constant should be raised past 24 MP, and even 24 MP needs step 1 (4:4:4 rotated = 562 MB). 50 MP reliably = steps 1–6; 7 is for comfort and for iOS. 100 MP = also raise the tiles format limit.

## Laws (language-neutral fixtures, written with each step)
- Admission: rows of (format, sampling, progressive, orientation, w, h, file, available) → accept or refuse with need; same table in Rust and TS; no pixel allocation before the verdict.
- Rows equal whole: for every fixture image the row path gives the same tile hashes as today's decoder; third-party oracle sharp (libjpeg, libpng) within the existing JPEG tolerance.
- Peak: a counting-allocator test decodes 4096×4096 baseline, progressive, PNG, rotated, and stays below the formula (and above half of it, so the formula is not loose).
- Cancel at any band leaves no tile referenced and no layer.
- Format limit: 8688×5792 canvas accepted; 16385 side and 64 Mi + 1 refused.

## Corrections after writing the code
- `MAX_CONTENT_PIXELS` bounds one text or shape layer, not the document canvas.
- The row path does not peak at file + 5 MB: the tile import keeps the encoded tiles until everything decoded, about 4 B/px (`notes-large-import-rows-2026-12-24.md`).
