# 🗜️ Raster encoders for the draw export (agent `encoders`, 2026-12-22)

`PX` = `🧰️framework/🔨️modules/🔲️pixels`, `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Failures, gaps, unverified

- **No Rust was compiled or run** (WebP encoder, GIF quantiser, GIF writing crate, all Rust tests). It was only re-read. Rust/TS byte identity of the GIF writer rests on the unrun Rust test.
- **LZW identity with stdio's `lzw_encode` is not tested against stdio's Rust.** It was compared (equal) with a literal JS transcription of it on the fixture cases and 400 random inputs.
- **No `bun test` and no `tsc`.** The new TS tests ran under node v24.22.3 with a scratch stand-in for `bun:test` (`/private/tmp/claude-501/s/648553828642/scratchpad/encoders/shim/run.mjs`). That is a hand check. The JPEG test case that compares with Rust files uses `Bun.file` and was skipped (no `JPEG_ROWS_ORACLE_OUTPUT`).
- **JPEG Rust/TS byte identity is not proven.** The fixture hex was written by the TS twin (sharp decodes it within the bounds). The Rust twin test decides it.
- **WebP size target (≤ 1.5 × libwebp) is missed on some flat images**: a 1024² diagram with thin anti-aliased strokes and 266 colours: 6082 vs 2366 B (2.57 ×). Synthetic periodic patterns are far worse (`many` rule 1024²: 17556 vs 464 B; 3 px stripes 512×384: about 2.25 ×). Missing against libwebp: cross-colour transform, per-region Huffman groups, cost-based parsing.
- **Rust VP8L round trip covers only files without predictor and palette**: the in-repo decoder (`OwnedWebpJob`) refuses those transforms. The other files are covered by byte equality with sharp-verified fixture hex.
- The in-repo VP8L decoder has so far only seen small files of other writers; it may refuse something this writer emits. The Rust test will show it.
- The new Rust tests observe releases (`largest_release_bytes`), not allocations; every buffer is released inside the observed scope, so this bounds them too. Not run.
- TS releases are garbage collection; the page-per-turn rule is exact only in Rust.
- WebP is about 20 % slower than before on images where the block predictor wins (the match is repeated to write the file).
- Convenience calls (`encodeWebp`, `encodeGif`, `quantizeGif`, `Pages.to_vec`/`toArray`, `lzw_encode`, `pack_sub_blocks`) build one whole buffer; they are not for export turns. Rust `encode_webp`/`encode_gif` are removed.
- The TS JPEG writer collects output in a `number[]`; JPEG was not part of the paging change.

## New crates

- `semio-framework-pixels-gif-encoding`: `PX/🎞️gif/✍️encode/📦️packages/🦀️rust/Cargo.toml` (depends only on pages).
- `semio-framework-pixels-pages`: `PX/📄️pages/📦️packages/🦀️rust/Cargo.toml` (no dependencies). Checked first: `PagedList`/`PagedBytes` and `PagedRaster` are funded, push-only, persistent structures without mutable page slices, so none fits mutable working arrays. This is the one helper (`Pages<T>`, TS `Pages`).

## Paged operation

- Input: `push_rows(band, first_row)`: rows in order, a band ≤ 1 MiB, a multiple of 8 rows except the last (64 rows at 3840, 16 at 16384). No RGBA copy of the image exists: WebP converts into its sample pages, GIF composites into its own.
- Turns: one `advance` either releases one buffer (≤ 1 MiB), or births one page, or works through at most 65536 pixels (GIF: or splits one box). `push_rows` births at most one page. Largest single allocation and largest single release: 1 MiB. A turn may birth up to two 1 MiB buffers (matcher ring or token page plus output page); a box split releases two buffers of ≤ 1 MiB.
- Output: WebP `output_length()`, then `take_page()` until `None` once done. GIF `take_page()` at any time (full pages early, the rest when done).
- Cancel: `cancel()`, then `advance` until `released()`, then drop.

## Every buffer, largest size in bytes

Stated by `WEBP_BUFFERS`, `GIF_QUANTIZE_BUFFERS`, `GIF_WRITE_BUFFERS` (Rust and TS, derived from the constants; numbers in the fixtures' `buffers`, asserted ≤ 1 048 576 in both languages).

| job | buffer | largest |
|---|---|---|
| all | one page of samples, tokens, indices or output | 1 048 576 |
| all | one input band (caller's) | 1 048 576 |
| WebP | match ring (262 144 × u32) | 1 048 576 |
| WebP | hash heads (65 536 × u32) | 262 144 |
| WebP | predictor modes (≤ 67 584 blocks) | 67 584 |
| WebP | mode image while writing transforms | 270 336 |
| WebP | green histogram per cache choice; colour cache; palette | 5 216; 4 096; 1 024 |
| GIF quantise | counts; each of three sums (262 144 × u32) | 1 048 576 each |
| GIF quantise | nearest-colour cache | 524 288 |
| GIF quantise | box bins | 1 048 576 |
| GIF quantise | one dither error row at width 16384 | 196 632 |
| GIF write | sub-block; palette | 255; 768 |

Small and not listed in the constants: colour sets and maps (≤ 257 entries), Huffman build vectors (≤ 2 607 entries), LZW dictionary (≤ 4 096 entries, under 128 KiB), page tables (one handle per page).

## Total memory and limits

| job | working memory (computed) | at 3840 × 2160 | limit for `raster_fits` (192 MiB budget) |
|---|---|---|---|
| WebP | ≤ 12 B/pixel + 2 MiB + untaken output; take 13 B/pixel + 2 MiB | ≈ 105 MiB | 15 300 000 pixels, side ≤ 16384 |
| GIF quantise | ≤ 4 B/pixel + 8 MiB | ≈ 40 MiB | 16 777 216 pixels, side ≤ 16384 |
| GIF write | 1 B/pixel + undrained pages | ≈ 10 MiB | (same) |

So 3840 × 2160 fits in both. No candidate keeps a token array while another is measured; only the last pipeline's tokens are kept. Measured in TS at 3840 × 2160 (`arrayBuffers`, includes uncollected garbage): WebP drawing 99 MiB, noise 160 MiB; GIF 77–79 MiB.

## JPEG: which encoder

Use the framework one, `semio_framework_pixels::jpeg_encoding::JpegRowEncoder` (`PX/📸️jpeg/✍️encode/🦀️.rs`, already mounted; the export crate already depends on pixels).

```rust
let mut encoder = JpegRowEncoder::new(width, height, quality, [255, 255, 255])?;      // Err: "jpeg-extent" (side 1..=16384), "jpeg-quality"
let mut page = Vec::with_capacity(JpegRowEncoder::MAXIMUM_APPEND_BYTES);              // 24576
while !encoder.done() {
    let consumed = encoder.encode(band, first_row, &mut page)?;                       // band: packed straight RGBA8 rows from first_row
    // consumed == 0: supply the next band. Drain `page` (keep its capacity) before the next call.
}
```

- Input: packed RGBA8 `&[u8]` rows; a band starts on a multiple of 8 rows and holds whole 8-row units unless it ends the image. The whole image with `first_row = 0` is valid.
- Resumable: at most 16 units (16×8×8 px) per call; `progress() -> (units_done, units)`; cancel by dropping it.
- Alpha: flattened over `background`. Quality: libjpeg scale 1..=100. Output: baseline JFIF, 4:4:4.
- TS twin did not exist. Written: `PX/📸️jpeg/✍️encode/🟦️.ts` (`JpegRowEncoder.encode(band, firstRow, output: number[])`, `encodeJpeg(...)`), single-precision arithmetic emulated with `Math.fround`.

Not `encode_jpg` (stdio `📸️jpg/…/🚪️io/✍️encoder`): it takes a whole `JpgSnapshot` plus `JpgEncodeOptions { quality, components }`, is one blocking call over full `f64` planes, **refuses** any alpha other than 255, and pulls the jpg artifact crate.

## GIF: one writer, in the framework

`PX/🎞️gif/✍️encode` (crate `semio-framework-pixels-gif-encoding`) holds `GifLzwEncoder` (`new`, `feed`, `finish`) / `lzw_encode`, `min_code_size_for`, `color_table_size_field`, `write_color_table`, `GifSubBlocks` / `pack_sub_blocks`, `GifIndexedImage` (paged `indices`) and `GifEncodeJob`. Refusals `Extent` (≤ 16 Mi pixels), `IndexLength`, `Palette`, `Index`. stdio must call it (edit plan 6-8); its calls keep their signatures.

```rust
use semio_framework_pixels::gif_encoding::GifEncodeJob;
use semio_framework_pixels::gif_quantize::{GifQuantizeJob, GifQuantizeOptions};

let mut quantise = GifQuantizeJob::new(width, height, GifQuantizeOptions { dither, matte, ..Default::default() })?;
quantise.push_rows(band, first_row)?;                       // every band, in order
while !quantise.advance(16_384).done {}
let mut write = GifEncodeJob::new(quantise.into_result().expect("done"))?;
loop {
    let done = write.advance(16_384)?.done;
    while let Some(page) = write.take_page() { sink(page); }
    if done { break; }
}
```

Quantiser: exact palette (order of first appearance) when it fits, else median cut over a 6-bit-per-channel histogram, optional Floyd-Steinberg; alpha < 128 → index 0 transparent; other alpha composited over `matte` (white). ≤ 16 Mi pixels, sides ≤ 65535, ≤ 9 B/pixel + 5 MiB.

## WebP

```rust
let mut job = WebpEncodeJob::new(width, height, WebpTransform::Auto)?;   // Extent
job.push_rows(band, first_row)?;                                          // every band, in order; Band
while !job.advance(16_384).done {}
let length = job.output_length();
while let Some(page) = job.take_page() { sink(page); }
```

TS: `new WebpEncodeJob(width, height, { transform })`, `pushRows`, `advance`, `outputLength`, `takePage`. Lossless including RGB under transparent alpha. Same bytes as before the paging change.

`Auto` measures up to three pipelines exactly and keeps the smallest: colour indexing with pixel bundling (≤ 256 colours; beyond the task list, needed to reach the target on large flat areas), subtract-green + 16×16 block predictor, subtract-green alone. LZ77 (lazy, window 2^18, chain 64), colour cache 0/4/7/10 bits, length-limited canonical Huffman. 
Duplication check (no other WebP encoder exists):
- VP8L distance map: **shared**. The encoder imports `semio_framework_pixels_vp8l::entropy::backref::PLANE` (edit plan 3 makes it `pub`).
- `PX/🗜️deflate`: `BitWriter`, `reverse_bits`, `build_codes`, `hash3`, `longest_match` are private, and built for bytes, a 32 Ki window and DEFLATE's fixed codes; only `zlib_compress`/`zlib_decompress` are public. Not shareable as is.
- `vp8l` colour-cache hash: only inside the funded `ColorCache::insert` over borrowed slots (needs an effect grant per pixel). One multiplication, kept local.
- `vp8l` prefix values (`extra_bits` in backref) are private and decode only; `vp8l-huffman` builds decode tables only, so length-limited code construction has no counterpart.

## The export codec (done, 2026-12-23)

`S/🚪️io/📤️export/📦️owned/🖼️codec` takes all four formats band by band. `RasterCodec::new(format, width, height, quality, dither)` takes no pixels; `next_row()` says how far the image is read; `demand()` and `held_bytes()` let the producer admit and report each step; every step appends at most `RASTER_SLICE_BYTES` (24 576). After a stop, `retire_step()` frees one buffer per step until `true`. A band may be larger than 1 MiB: WebP and GIF take it in pieces. The producer's edits are 2.8 and 2.24 to 2.26 of `🧾️edits/export-route.json`.

New in the jobs: `held_bytes()` on `Pages`, `WebpEncodeJob`, `GifQuantizeJob` and `GifEncodeJob`; `GifQuantizeJob::take_result()` replaces `into_result()`. The quantiser's box split no longer sorts a copy: it could release just over 1 MiB in one step. Same cut on 30 000 random boxes, same bytes in every fixture. `splitOrder` is gone from the buffer table.

The edit list `🧾️edits/raster-encoders.json` replaces the edit plan below; it is complete. In stdio only the 87a file changes: it re-exports the framework functions, so 89a keeps its calls.

## Checks actually run (TypeScript only, node v24.22.3, sharp 0.34.5)

- Test files under the `bun:test` stand-in: pages 1/1, WebP 6/6, quantiser 5/5, writer 5/5 (JPEG twin unchanged, 2/2 earlier).
- Every earlier fixture gives the same bytes. The new `pages` rows (600 × 500, plus 1100 × 1000 for the writer) were written by the unpaged code before the change and are reproduced: page boundaries fall inside a match, a predictor block and a dither row.
- 1024 × 1024, one run of nine repetitions each, best time in ms, before → after paging (machine load 8–16, ±20 %):

| image | WebP | GIF quantise | GIF write |
|---|---|---|---|
| drawing | 81 → 95 | 30 → 20 | 21 → 18 |
| gradient | 121 → 139 | 15 → 17 | 19 → 22 |
| noise | 637 → 754 | 135 → 157 | 38 → 40 |
| many colours | 124 → 145 | 113 → 106 | 36 → 29 |

(gradient WebP from three extra runs; the first pass read 251 under load.) At 3840 × 2160 the longest `advance(65536)` was: WebP drawing 29 ms, noise 247 ms (load 15); GIF 5 / 21 ms.

## Files (all new)

- `PX/📄️pages/{🦀️.rs, 🟦️.ts, 📦️packages/🦀️rust/Cargo.toml, 🧪️tests/🔬️unit/…}`, `PX/📦️packages/🟦️typescript/📄️pages/🟦️.ts`

- `PX/🌐️webp/✍️encode/{🦀️.rs, 🟦️.ts, 🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}, 🧪️tests/🧫️fixtures/🔣️.json}`
- `PX/🎞️gif/🎨️quantize/{🦀️.rs, 🟦️.ts, 🧪️tests/…}` (same layout)
- `PX/🎞️gif/✍️encode/{🦀️.rs, 🟦️.ts, 📦️packages/🦀️rust/Cargo.toml, 🧪️tests/…}`
- `PX/📸️jpeg/✍️encode/{🟦️.ts, 🧪️tests/🪞️twin/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}}`
- `PX/📦️packages/🟦️typescript/{🌐️webp/✍️encode, 🎞️gif/🎨️quantize, 🎞️gif/✍️encode, 📸️jpeg/✍️encode}/🟦️.ts` (public entries)

## Phase B edit plan

Anchors were read from the current files. Not verified: that the resulting tree compiles.

0. Root `Cargo.toml`, `members` — also add `"🧰️framework/🔨️modules/🔲️pixels/📄️pages/📦️packages/🦀️rust",`; and after `    "🧰️framework/🔨️modules/🔲️pixels/🎞️gif/📥️decode/📦️packages/🦀️rust",` add:
```toml
    "🧰️framework/🔨️modules/🔲️pixels/🎞️gif/✍️encode/📦️packages/🦀️rust",
```
1. `PX/📦️packages/🦀️rust/🦀️.rs` — after `pub mod jpeg_encoding;` add:
```rust

#[path = "../../🌐️webp/✍️encode/🦀️.rs"]
pub mod webp_encoding;

#[path = "../../🎞️gif/🎨️quantize/🦀️.rs"]
pub mod gif_quantize;

pub use semio_framework_pixels_gif_encoding as gif_encoding;
pub use semio_framework_pixels_pages as pages;
```
2. `PX/📦️packages/🦀️rust/Cargo.toml` — after the line `semio-framework-2d = { path = "../../../◻️2d/📦️packages/🦀️rust" }` add:
```toml
semio-framework-pixels-gif-encoding = { path = "../../🎞️gif/✍️encode/📦️packages/🦀️rust" }
semio-framework-pixels-pages = { path = "../../📄️pages/📦️packages/🦀️rust" }
semio-framework-pixels-vp8l = { path = "../../🖼️image/📥️decode/🧬️vp8l/📦️packages/🦀️rust" }
```
and after `semio-framework-trace = { path = "../../../⏱️trace/📦️packages/🦀️rust" }` (dev-dependencies) add:
```toml
semio-framework-pixels-vp8l-job = { path = "../../🖼️image/📥️decode/🧬️vp8l/🎞️job/📦️packages/🦀️rust" }
```
`PX/🖼️image/📥️decode/🧬️vp8l/🎨entropy/📏️backref/🦀️.rs` — replace `const PLANE: [(i8,i8);120] = [` with:
```rust
/// 🧭️ The 120 two-dimensional distance codes as `(x, y)` offsets (RFC 9649 §5.2.2).
pub const PLANE: [(i8,i8);120] = [
```
3. `PX/📸️jpeg/✍️encode/🦀️.rs` — at the end, after `mod tests;` add:
```rust

#[cfg(test)]
#[path="🧪️tests/🪞️twin/🦀️.rs"]
mod twin_tests;
```
4. `PX/📦️packages/🟦️typescript/package.json` — replace `"./editing": "./✍️editing/🟦️.ts",` with:
```json
"./editing": "./✍️editing/🟦️.ts",
    "./gif/encode": "./🎞️gif/✍️encode/🟦️.ts",
    "./gif/quantize": "./🎞️gif/🎨️quantize/🟦️.ts",
    "./jpeg/encode": "./📸️jpeg/✍️encode/🟦️.ts",
    "./pages": "./📄️pages/🟦️.ts",
    "./webp/encode": "./🌐️webp/✍️encode/🟦️.ts",
```
5. `PX/🧪️testing/🧭️ownership/🔣️.json` — in `strictRoots` and `testRoots` (the ownership test may pin these lists; check it): before `"🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts"` add the sources
```json
"🧰️framework/🔨️modules/🔲️pixels/📄️pages/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🌐️webp/✍️encode/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🎨️quantize/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🎞️gif/✍️encode/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/✍️encode/🟦️.ts",
```
and before `"🧰️framework/🔨️modules/🔲️pixels/🧪️testing/🧭️ownership/🧪️tests/🟦️.ts"` add
```json
"🧰️framework/🔨️modules/🔲️pixels/📄️pages/🧪️tests/🔬️unit/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🌐️webp/✍️encode/🧪️tests/🔬️unit/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🎨️quantize/🧪️tests/🔬️unit/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/🎞️gif/✍️encode/🧪️tests/🔬️unit/🟦️.ts",
    "🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/✍️encode/🧪️tests/🪞️twin/🟦️.ts",
```
6. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust/Cargo.toml` (this crate compiles both `io` files through `🪞️mirror/🦀️.rs`) — after the line starting `semio-framework-dsl-record-derive = ` add:
```toml
semio-framework-pixels-gif-encoding = { path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎞️gif/✍️encode/📦️packages/🦀️rust" }
```
7. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/🚪️io/🦀️.rs`:
 - after `use crate::STDIO_GIF_DOCUMENT_SCHEMA;` add `use semio_framework_pixels_gif_encoding::{color_table_size_field, lzw_encode, min_code_size_for, pack_sub_blocks, write_color_table};`
 - delete, each with its doc and `// 🚫️async` comment: `struct BitWriter` with its `impl` (`BitReader` stays), `pub fn lzw_encode`, `pub fn pack_sub_blocks`, `pub fn color_table_size_field`, `pub fn write_color_table`, `pub fn min_code_size_for`. Signatures are identical, so callers in this file stay as they are. In `🚪️io/🧪️tests/🔬️unit/🦀️.rs` of 87a add `use semio_framework_pixels_gif_encoding::lzw_encode;` below its `use` lines. In the doc of `lzw_decode`, `[`lzw_encode`]` still resolves through the import.
8. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/🚪️io/🦀️.rs`: after `use crate::standards::v87a::subsets::any::io as codec;` add `use semio_framework_pixels_gif_encoding::{color_table_size_field, lzw_encode, min_code_size_for, pack_sub_blocks, write_color_table};` and replace `codec::write_color_table`, `codec::pack_sub_blocks`, `codec::min_code_size_for`, `codec::lzw_encode`, `codec::color_table_size_field` with the bare names (`codec::unpack_sub_blocks`, `codec::interlace_rows`, `codec::Rgb` stay). In `🚪️io/🧪️tests/🔬️unit/🦀️.rs` of 89a: after `use crate::standards::v87a::subsets::any::io as codec;` add `use semio_framework_pixels_gif_encoding::color_table_size_field;` and replace `codec::color_table_size_field(` with `color_table_size_field(`.

Callers found (searched only stdio `🎞️gif` and `✏️s/🔌️plugins/🖨️raster`): the two `io` files and their two unit test files; nothing in `🖨️raster`. The 89a generator's test reader has its own `encode_gif` and stays as an independent oracle.

Then run: the pages, gif-encoding, stdio gif (87a and 89a io) and pixels Rust tests, the export crate tests, the four TS test files; for the JPEG pair run the Rust test with `JPEG_ROWS_ORACLE_OUTPUT=<dir>` first and then the TS twin test with the same variable.
