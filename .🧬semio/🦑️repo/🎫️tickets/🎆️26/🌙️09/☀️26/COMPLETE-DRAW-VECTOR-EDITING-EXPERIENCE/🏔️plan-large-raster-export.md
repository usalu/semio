# 🏔️ Large raster export: 4K, 8K, A2 at 300 dpi (agent `export-plan`, 2026-12-23)

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `PX` = `🧰️framework/🔨️modules/🔲️pixels`, `PAINT` = `S/🧬️schema/🎬️scene/📷️raster/🦀️.rs`, `PREP` = `S/🧬️schema/🎬️scene/📋️prepare/🦀️.rs`. Line numbers were read on 2026-12-23.

## Answers to the band painter (a38dfb3755ffdd9a3), 2026-12-23

**Update, 2026-12-23 (main session):** `covering_close_grant` will probably not come, because the painter now keeps every buffer at or below 1 MiB, even with blur. What is said about it below is outdated. Rule for all sides: no buffer above 1 MiB. WebP and GIF are mounted once their encoders keep to it.

**Update, later on 2026-12-23:** they do now. WebP and GIF take bands like PNG and JPEG and hold no buffer above 1 MiB. Limits: WebP 15,325,341 pixels, GIF 16,777,216, sides 16,384. Points 2 and 3 below and the section "WebP and GIF" are outdated.

From the session "Draw: colour, export, view". Read in the code, nothing run.

**1. Band buffer: yes, as an owned hand-over.** The painter gives the filled band away and gets the same buffer back empty; at most two exist. Nothing is borrowed across turns: `RasterCodec::advance(band: &[u8], first_row, …)` borrows only for one call, and the producer owns the band in between. The rules of the codec:
- it is called several times per band (PNG 4,096 filtered bytes, JPEG 16 units per call) and says when the band is used up; only then does the buffer go back;
- `first_row` is the band's row in the whole image; packed rows, straight RGBA8, no padding;
- every band starts on a multiple of 8 rows and holds a multiple of 8, except the last (JPEG);
- cancel and errors: the producer owns the band and releases it; the codec holds nothing of it.

**2. Buffers of at most 1 MiB.**

| | own buffers | input |
| --- | --- | --- |
| PNG, JPEG | staging of 24,576 B, output pages of 3,072 B: fine | takes a band in pieces |
| WebP, GIF | **break the limit, see below** | whole image |

A 256-row band need not be one buffer. The codec accepts it as several owned pieces, each with its own `first_row`. Rows per piece: `max(8, floor8(1,048,576 / (4 · width)))`, that is 64 at 3840, 32 at 7680 and 7016, 16 at 16,384. Painting stays at 256 rows, so geometry and effect margins are not repeated more often; only the finished band is stored in pieces. If the compositor can write only one contiguous buffer, one buffer per band with `covering_close_grant` is also fine for the codec.

`covering_close_grant` for the worker's close is the right fix in my view, because tiles, masks and effect buffers exceed 1 MiB anyway. Please prepare it for both sides; I add nothing of my own.

**3. Correction to my own plan: WebP and GIF.** The limits in section 2 (about 9.9 and 16.7 megapixels) count total memory only. They ignore the grants per turn:
- *Release, 1 MiB:* the RGBA image alone exceeds it from 512 x 512 on; WebP's match table holds 262,144 entries (2 MiB native, 1 MiB in wasm32) for any larger image. Without `covering_close_grant` neither format can be closed cleanly by a worker step.
- *Capacity, 16 MiB per allocation:* the contiguous RGBA image alone ends at 4,194,304 pixels (2048 x 2048). So 3840 x 2160 does not work in WebP or GIF, even with `covering_close_grant`.

Consequence: until their large arrays are stored in pages of at most 1 MiB, WebP and GIF get a limit of 4,194,304 pixels, and they are mounted only after `covering_close_grant` exists. Whether every other single array of the two encoders stays under 16 MiB at that size still has to be counted. The paged arrays are work for this session; not written yet.

**4. The two corrections to section 3** (running sum of the blur, fraction of the shadow offset) are accepted; `🎨️effects-rendering.md` is right where the two differ.

## Failures, gaps, unverified

- **No Rust compiled or run.** The painter change (section 3) is a plan for its owner, not edit text.
- **3840 × 2160 is not proven even after the ready edits.** The painter's image is one 31.6 MiB allocation. `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT` (`🏇️mounted-owner/🦀️.rs:58`) grants 16 777 216 B capacity and 1 048 576 B release per turn; `covering_grant` can widen a grant for some steps. Which grant the export command's turns get was not read. If it is the 16 MiB one, the painter refuses before any encoder runs, and only section 3 (7.5 MiB per band) cures it. The same limit would have refused the old PNG reservation. First thing to check after compiling.
- **8K and A2 do not work without section 3.** The painter admits at most 16 777 216 pixels (`PAINT:87` → `validate_extent`, `PX/🖼️image/📜️contract/🦀️.rs:4`), although `RasterSelection::extent` allows 67 108 864 (`PREP:716`). Until then they are refused before work, naming the largest scale that fits.
- "Banded equals unbanded" is argued from the code, not run. One point is only measured: the box blur's running `f64` sum depends on where a line starts in principle; a Node check of the TS filter (64 × 600, random and flat input, σ 1 to 12, with shadow, 128-row bands with the margin) gave 0 differing samples of 153 600 per case. That is evidence, not proof; the equality test of section 3 decides it.
- The memory table is computed from the allocation sizes, not measured.
- TS keeps `PngEncodeJob` (stored blocks, 64 MiB cap, so it accepts 4K); Rust and TS PNG bytes differ, pixels do not.

## 1. Targets and what delivers them

| Size | PNG, JPEG | WebP | GIF |
| --- | --- | --- | --- |
| 3840 × 2160 (8.3 Mpx) | ready edits of `📤️plan-export-route.md`, subject to the grant above | same | same |
| 7680 × 4320 (33.2 Mpx) | needs painter bands (section 3) | refused, largest scale named | refused, largest scale named |
| 7016 × 4961 (34.8 Mpx) | needs painter bands | refused | refused |

## 2. Encoders (ready, in the route plan's section 2)

- **PNG: use `PngRowEncoder`** (`PX/📷️png/✍️encode/🧵️rows/🦀️.rs`). It already does what was asked: rows in bands, one IDAT per 4 096 filtered bytes, LZ77 inside the block, a verbatim block when the fixed code would expand, at most `MAXIMUM_APPEND_BYTES` (4 736) per call, no whole image encoded or filtered. **`PX/📷️png` does not change**, so no other user of `PngEncodeJob` and none of their tests is touched (image emission in `S/🚪️io/🖼️image`, the SVG writer's embedded images, the raster plugin, the UI targets). Only the draw export stops using it, and its test `drawing_compressed_png_original_funding` is replaced (section 7).
- **JPEG: `JpegRowEncoder`**, already banded. `RasterCodec` now gives it its own 24 576 B page and appends what each step wrote (the audit's finding: it needs the spare on every call).
- **Stepwise reservation**: rows go through `staging` (≤ 24 576 B) into 3 072 B pages of `raw.pages`, one list reservation or page per turn (`page_step`). Nothing is regrown, so no large release happens in a turn. The limit is applied to the bytes written.
- **`RasterCodec::advance(band, first_row, …)`** already takes bands, so section 3 needs no encoder change.
- **Errors**: only a file over the limit is `download-size`; a size no writer takes is `raster-size`; alignment, page and quality errors are `encoder`.

### WebP and GIF

Both need the whole image (WebP: global statistics and matches over a 2^18 window; GIF: a histogram of all pixels before the first index).

| | working memory, with the RGBA copy | pixel limit (`raster_fits`) |
| --- | --- | --- |
| WebP | 20 B/px + 2 MiB | 9 961 472 (192 MiB budget), side 16 384 |
| GIF | 9 B/px + 5 MiB | 16 777 216 (the encoder's), side 16 384 |

The refusal happens in the command's `header` step, before the source is handed to a serializer: fault `drawing.export.raster-size` with the parameter `scale` from `largest_fitting_scale` (hundredths, rounded down). Notice: EN "The image is too large for this format. The largest scale that fits is {scale}." DE "Das Bild ist für dieses Format zu groß. Die größte passende Skalierung ist {scale}." A selection export is only sized once the painter has the selection's extent; its refusal then names the requested scale, not the fitting one (gap).

**Two-pass banded GIF** (paint all bands for the histogram, paint them again to map and write): memory would fall to one band plus about 5 MiB at any size, the exact-palette case and dithering both stream. It costs painting twice, a second entry point in `GifQuantizeJob` and a fed `GifLzwEncoder`. **Not worth it now**: a 35 Mpx GIF of 256 colours is a rare wish and PNG covers it.

**Why the WebP code-length loop ends** (`PX/🌐️webp/✍️encode/🦀️.rs:86`, bare `loop`): a pass that does not return replaces every weight `w` by `(w + 1) >> 1`. That stays at least 1 and is smaller than `w` whenever `w > 1`, so after at most 32 passes (`u32` frequencies) all weights are 1. With equal weights the two-queue build gives a balanced tree of depth `ceil(log2 count)`. The callers pass at most 280 + 1024 symbols with limit 15 (depth 11), 40 distance symbols (6), and 19 code-length symbols with limit 7 (5). So the loop returns within 33 passes.

## 3. Painter: bands (plan for its owner)

### What is there

- A band can already be *expressed*: `RasterSceneInput { width, height, origin, … }` paints any window by moving `origin`. **That is not pixel-exact**: a shape's tile is cut at the window edge, `PathRasterJob` subtracts the tile origin from the transform, and another origin gives other floating-point coverage and paint coordinates.
- The painter consumes its input: `paint()` takes `segments`, `fill` and `stroke` out of the node (`PAINT:145`). One job per band would need copies of the scene.
- Retired painters, samplers and compositors are only archived; their masks stay until the job closes. Per node about 2 B per tile pixel.
- All node tiles together are bounded by `max_pixels` (`reserve_pixels`, `PAINT:113`): three full-canvas layers at 8K already exceed 67 108 864.
- The compositor is already banded: `CompositeJob::new_banded`, `band()`, `next_band()` (`PX/🧩️compositing/🦀️.rs:153,233,239`, 256 rows, documented as equal to a whole-canvas job). The draw painter uses `new_owned` (`PAINT:103,151`).

### What an effect needs beyond the band

- Blur σ reaches `ceil(3σ)`; a shadow adds `ceil(max(|dx|, |dy|) + 3σs) + 1` (`effect_spread`). Nested scopes add up (`reach()`, `PAINT:95`).
- Group opacity, blend modes and masks (mask blend groups) are per pixel: nothing.
- **Do not re-clamp a region to the band.** Unbanded, `close_effect` clamps a region to the canvas plus its own spread. Banded must compute that same rectangle and then intersect it with the band plus the margin; clamping to the band instead would cut inner effects differently.
- The shadow's fraction is taken from `line - dy` (`✨️effect`, stage 3); taking it from `dy` alone makes it independent of the first line. Do that with the change.

### Change

New pure module, written: `PX/🎞️bands` (`BAND_ROWS` = 256, `band`, `shape_rows`; Rust, TS, fixtures; mount `#[path = "../../🎞️bands/🦀️.rs"] pub mod bands;` in `PX/📦️packages/🦀️rust/🦀️.rs`).

Rule: every rectangle (path tile, image crop, effect region) is computed exactly as today for the whole canvas; then only its rows `shape_rows(top, bottom, band, margin)` are painted, with the tile origin unchanged. `margin` is the sum of the spreads of the effect scopes around it, itself included.

1. `RasterSceneJob::new_banded(input, band_rows)` with `band()` and `next_band()` like the compositor (the row count is a parameter so tests can use small bands). Banded validation uses `validate_canvas`; `pixels`, `entries`, `closed`, the stack, images and asset admission reset per band.
2. `paint()`: add `rows: (first, count)` to `PathRasterInput`; publish the tile translated by `first`. `shape_rows` = `None` → `finish_node`.
3. Keep the geometry: `RasterSceneContent::Path` holds `segments: Arc<…>` (and the paints are cloned) instead of being taken.
4. `PathRasterJob` (`S/🧬️schema/🧮️geometry/📷️raster`): candidate and masks sized `width × count`; painting samples at `y = first + row + 0.5`. `CoverageJob` (`PX/🖊️coverage`): start at row `first`, stop at `first + count`, clamp edges to that range, write at `row - first`. Each scanline depends only on its own events and crossings, so the values are those of the full tile.
5. `AffineImageJob`: the same row window for its coverage and sample `y`. Direct (unsampled) images are published whole.
6. `close_effect`: intersect the region with the band as above; an empty one publishes nothing.
7. Final compositor: `width × band.rows` at `[origin.x, origin.y + band.top]`.
8. `next_band()` first closes the retired children of the band (the `close_one` path the painter already uses), so nothing accumulates.
9. `DocumentRasterJob` forwards `band()` / `next_band()`; TS twins the same.
10. Producer: per band `raster.advance` until `band()`, `codec.advance(band, top, …)` until the writer has consumed it, `next_band()`. JPEG bands of 256 rows satisfy its 8-row rule. Flatten on white per band. WebP and GIF copy the bands into one image first. Then `EXPORT_CANVAS_PIXELS` becomes 67 108 864 in `export_runs` (Rust, TS, `fits`, `sizes`, `largest` rows).

Test: banded equals unbanded, byte for byte, at band rows 8, 64 and 256, over the existing raster fixtures plus one scene with nested blur and shadow, a mask group, a rotated image, a pattern, a conic gradient and a dashed stroke, at an origin that is not a whole number.

### Cost and band height

Pixel work is unchanged except the margins: a factor `(256 + 2m) / 256` inside effect scopes (σ 12: `m` = 36, +28 %). Per band every node's bounds are walked again, and each node meeting the band flattens, outlines and sets up coverage again: 9 bands at 4K, 17 at 8K, 20 at A2. **Recommend 256 rows**, fixed: it is the compositor's tile row and a multiple of 8. A node as tall as the canvas pays its geometry 20 times; if that shows, cache the flattened contours per node across bands.

## 4. Output limit

**Why 24 MiB and not 32:** the download limit of 32 MiB counts base64 text, which is a third longer than the file. 32 MiB of text hold 24 MiB of file. Both are the same limit; a larger number here would only make the download fail later, after all the work. More needs binary pages or the streamed download below.

`ARTIFACT_SEGMENTED_DOWNLOAD_TOTAL_BYTES: usize = 33_554_432` (`🔌️plugin/📜️declaration/🎞️media/🦀️.rs:44`) caps what one download carries. The export publishes base64: `let capacity_bytes = input.len().div_ceil(3) * 4;` over pieces of `ArtifactOutputChunks::CHUNK_BYTES/4*3` = 3 072 B (export `🧵️export/🦀️.rs:19,242`). 3/4 of 33 554 432 is 25 165 824: `pub const RAW_OUTPUT_LIMIT:usize=25_165_824;` (`📦️owned/🦀️.rs:13`). So a file or archive is at most 24 MiB. A photo-like 8K PNG can exceed that and is refused while writing (`download-size`).

Later step, streamed download: publish the handle when the first pages exist and let the host drain while the producer appends, with the cap applying to pages in flight instead of the whole file. Needs `ArtifactOutputChunks` to accept drain before `seal` and a name and type known up front; the size stays unknown until the end.

## 5. Several scales

Ready in the route plan's section 4: runs go one after the other; each finished file is written into a paged ZIP as soon as it exists (`BundleWriter::entry` reads it page by page), then its pages are retired one per turn; the central directory follows the last run. Held at most: the archive (≤ 24 MiB) and one file (≤ 24 MiB). The painter and encoder of a run are closed before the next starts.

## 6. Memory, MiB, computed

Scene assumed: three full-canvas filled layers; the effect row adds one full-canvas blur and shadow scope with a 36 px margin. "Today" is the code as it is; "ready" the route edits; "bands" after section 3 (256 rows).

**Painter** (node tiles 4 B/px each, masks 2 B/px per path, output 4 B/px; effect 68 B/px):

| | 4K | 8K | A2 |
| --- | --- | --- | --- |
| today and ready: layers + masks + output | 95 + 47 + 32 = 174 | refused (would be 696) | refused (would be 730) |
| today and ready: one effect, extra | 538 | refused | refused |
| bands: layers + masks + output band | 14 + 7 + 4 = 25 | 29 + 14 + 8 = 51 | 26 + 13 + 7 = 46 |
| bands: one effect, extra | 82 | 163 | 149 |

**Encoder working memory** (without the image the painter hands over):

| | 4K | 8K | A2 |
| --- | --- | --- | --- |
| PNG today (`PngEncodeJob`, one reservation) | 36, refused at 24 | 142, refused | 149, refused |
| PNG ready and bands | < 0.1 | < 0.1 | < 0.1 |
| JPEG ready and bands | < 0.1 | < 0.1 | < 0.1 |
| WebP (with its image) | 160 | 635, refused | 666, refused |
| GIF (with its image) | 76 | 290, refused | 304, refused |

Painting all of an image for WebP or GIF adds its 32 MiB at 4K. A JPEG export does not exist today.

**Output** (all formats): today one contiguous file ≤ 24 plus the download chunks ≤ 32. Ready: pages ≤ 24 plus chunks ≤ 32; with several scales archive ≤ 24, one file ≤ 24, chunks ≤ 32. WebP and GIF hand over a whole file (≤ 24) that is held while it is paged, and until close.

## 7. Test of the limit

New file, written: `S/🚪️io/📤️export/📦️owned/🧪️tests/🏔️large-raster/🦀️.rs`. It asserts that `PngEncodeJob::birth_demand` refuses 3840 × 2160 under `RAW_OUTPUT_LIMIT` (bound 35.6 MiB), and that `RasterCodec` writes the same size row by row within the limit, decoded pixel-exact by the `png` crate. Mount it with the route edits applied (find text occurs once, checked):

File `S/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs`, find:
````
mod demo_default;
````
replace with:
````
mod demo_default;
#[path = "🏔️large-raster/🦀️.rs"]
mod large_raster;
````
It does not show that the command delivers a 4K file through real grants; add a `canvas-laws` case (`width: 3840, height: 2160`) and see section "Failures".

## 8. Progress text with the scale (for `🧵️plan-job-progress.md`, its owner)

The export needs, per step: done and total runs, and a label that holds the typed scale: EN "2x, 2 of 3", DE "2x, 2 von 3". `ArtifactCommandWorkStep::{Pending,Progress}` carry `preview: &'static [u8]`, so the scale cannot be in it; the route edits send "Export 2 of 3". That plan's `measure() -> (done, total)` covers the counts (export: rows encoded, or runs). For the label it needs one more hook beside `measure`, writing the `{en,de}` bytes into the job's `measured` buffer when the work has its own: for example `fn stage_text(&self, output: &mut [u8]) -> usize { 0 }`. The export writes `{"en":"2x, 2 of 3","de":"2x, 2 von 3"` there without allocating.

## New files and checks

Written now: `PX/🎞️bands/{🦀️.rs,🟦️.ts,🧪️tests/…}`, the `🏔️large-raster` test; `export-runs` (row limits, `largest_fitting_scale`), `🖼️codec` (PNG, own pages, error kinds) and `📚️bundle` (entry by entry) changed. No new crate; `PX/🎞️bands` is a module of `semio-framework-pixels`.

Node hand checks (stand-in for `bun:test`, small images): export-runs, bundle, bands and codec TS tests pass; the blur check above.
