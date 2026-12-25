# 🚰️ Baseline JPEG as rows, stage 2 first part (`l3-jpeg-rows.patch`, raster-colour, 2026-12-24)

sha256 `cf2420ec1a00ba9e02c9048af435b8a9775c6efa6b0f7892c431dc342dc3a62a`, `patch -p1` dry run on l3 clean.

New crate `semio-framework-pixels-jpeg-rows` (`📸️jpeg/🚰️rows`, Rust and TypeScript), plus its line in `Cargo.toml` and `📋️build-owners.json`. **Not wired into the import.** `Cargo.lock` is not touched.
`JpegRows::new(file, max_pixels)`, then `step(units)` answers `Pending`, `Row(rgba)` or `Done`, the shape `TileImport::rows` takes. Holds the file, one MCU band per component and one row.

## Checked
- TypeScript, under plain `node`: byte-identical to the current TS decoder on 24 generated files (sizes 1×1 to 333×129; 4:2:0, 4:4:4, grey, optimised tables) and the baseline files of its fixture, restart markers included; 4:4:4 within 3 and grey within 1 of sharp. Every truncation of the fixture files is refused; progressive is refused.
- In 4:2:0 both decoders differ from sharp by up to 119 on a chroma torture picture (mean about 4): they repeat chroma samples, libjpeg interpolates. Same output as before, but a visible quality gap worth its own change (both decoders together).
- **Rust: parses, not compiled, not run.** `rows.test.ts` was not run under bun.

## Still to do for 50 MP
1. A `TileRows` adapter in the import, and an admission formula for the row path (file + bands, no whole picture).
2. Non-interlaced PNG through the existing `TileImport::png` (colour conversion, text metadata and the 16-bit notice per row).
3. Rotation tile by tile.
4. Progressive: `i16` is enough for 8-bit JPEG (coefficients before dequantization stay within ±2048, refinement only fills bits below that), which halves the largest block: 4 → 2 bytes per sample. Change in `📥️decode`, not made.
