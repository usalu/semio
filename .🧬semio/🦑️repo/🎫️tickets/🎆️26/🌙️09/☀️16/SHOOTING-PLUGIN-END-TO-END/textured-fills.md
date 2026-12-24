# 🎨️ Textured fills

A textured primitive is painted with one colour: the linear-light, area- and alpha-weighted mean of its base colour texture over the UVs its triangles cover, times the base colour factor. Binding text: `clean-drawing-contract.md`, "Textured materials".

## Code
| Part | TypeScript | Rust |
|---|---|---|
| Kernel | `host-ports/🎨️texture-mean` | `📐️projection/🎨️texture-mean` |
| Use | `🖋️drawing/🧵️textures`, facet paint in `🔭️view`, section ink in `✂️section` | exporter `🧱️model` (`Extraction`), bounded: 64 KiB of texels per step |
| Texels | texture data, else `OffscreenCanvas` | leased raster rows (`World3dMeshAppearance::texture_extent`, `texture_rows`); `lend()` acquires its own leases, so PNG `flat`/`tones` see them |
| Cache | per geometry and texture | with the retained `IconSvgModel` |

## Choices
- Textures above 256 texels per side are box filtered to 256.
- Degenerate UVs (palettes) count the texel at each triangle's centre.
- Alpha weights the colour; opacity stays the material's.

## Checks
- Fixture `🧪️tests/🧫️fixtures/🎨️texture-mean` (13 cases, written by `texture-mean-fixture.py`, exact values).
- TypeScript: 20 pass; `sharp` compositing with wrap extension and three.js sRGB decoding agree within 0.01; drawing tests (flat, tones, shaded, plain and tiled) give one region of the expected colour.
- TypeScript timing (100k triangles, 2048² texture): reduce 68–81 ms in steps of at most 2.5 ms, triangles 141–219 ms, once per model.
- Rust: the kernel passes the shared fixture (`linework-isolation.py`, 41 pass); the exporter integration compiles and its 29 tests pass against stub appearance types (`native-svg-export-isolation.py`).
- Not compiled: `texture_extent`, `texture_rows` and the leases of `lend()` in `semio-os-infinite-world-model`. No fleet machine had the 6144 MB headroom the check needs (2026-12-23 23:00 to 24:00). The next renderer or Shooting build compiles them.
- No Rust test draws a textured mesh through the exporter.

## Limits
- TypeScript reads images through `OffscreenCanvas`; without it (Bun) only data textures are read.
- `KHR_texture_transform` is honoured by TypeScript (three.js matrix). The Rust exporter uses the decoded UVs as they are.
- JPEG decoders may differ by one level between React and Rust.
