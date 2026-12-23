# BMP, TIFF and WebP import (phase 3)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `PX` = `🧰️framework/🔨️modules/🔲️pixels`.

No Rust was compiled or run.

## Open: one file I could not claim

`X/✏️editor/🔌️app-assembly/🦀️.rs` was held by other agents on every try. Until these three edits land, paste of BMP, TIFF and WebP is not offered.

- `import_stdio_kinds`: `vec!["stdio.bmp".into(), "stdio.gif".into(), "stdio.jpg".into(), "stdio.png".into(), "stdio.tiff".into()]`. There is no WebP stdio artifact, so no WebP kind.
- `ActionArgDef::media_clipboard`: `&["image/png", "image/jpeg", "image/gif", "image/bmp", "image/tiff", "image/webp"]`.
- `.action_describe("importPng", …)` EN: `Adds a PNG, JPEG, GIF, BMP, TIFF or WebP file as an editable layer. Photos are turned upright; of an animated GIF only the first frame is imported.`
  DE: `Fügt eine PNG-, JPEG-, GIF-, BMP-, TIFF- oder WebP-Datei als bearbeitbare Ebene hinzu. Fotos werden aufrecht gedreht; von einem animierten GIF wird nur das erste Bild importiert.`

## Done

- Crates: `semio-framework-pixels-decode-turn`, `-bmp`, `-tiff`, `-webp` (`PX/{🎟️decode-turn,🧇️bmp,🗂️tiff,🕸️webp}`), registered in the root, framework and raster `Cargo.toml` and in `📋️build-owners.json`.
- Ingress (`X/✏️editor/🎞️reserved-import/🪜️base64`): signatures, decode, TIFF and WebP EXIF orientation, pixel-limit notice, one fault code per unsupported variant (`UNSUPPORTED_REFUSAL_CODES`).
- Fault notices: 17 codes with the decoders' own EN and DE sentences; `raster.import.png` and `raster.import.png-file` no longer say PNG only.
- Picker accept list and data URL prefixes, with `fixture.json` cases.
- Fixtures and Rust tests per decode crate; `import-png/🧪️tests/extended-formats.json` for the ingress test.
- Fixture generator: `generate-extended-format-fixtures.ts` (BMP regeneration needs macOS `sips`); tables: `generate-webp-tables.py`.

## Parent has to

1. Make the app-assembly edits above.
2. Update `Cargo.lock` (root and raster).
3. Compile and test the four decode crates, the raster import ingress, the raster fault-notice crate, the raster editor and its commands.

## Test results (bun)

- 74 pass, 2 fail over the 7 files (3 decode fixtures, `extended-formats`, `refusals`, `formats`, raster fault notices).
- Both failures are in the fault-notice census and name other work in progress: `raster-camera-requires-retained-work`, `raster.gradient.invalid`, `raster.retouch.pixels-only`, `raster.retouch.invalid`, `mutation.apply.invalid-canvas`, `mutation.apply.invalid-guides` have no notice; `raster.view-aid.invalid` is declared but not written by any source.

## Third-party oracles

- TIFF, WebP: sharp.
- BMP: macOS ImageIO (`sips`), and a reader written from the specification in the TS test. ImageIO truncates 5-bit channels; the `rgb16-555` pixels are scaled to the full range instead.

## Not supported

- BMP: embedded JPEG or PNG, Huffman, other header versions, other bit depths.
- TIFF: BigTIFF, a second page that is not a thumbnail, other than 8 bits per sample, CMYK, YCbCr, Lab, separate planes, float or signed samples, more than one extra sample, old-style LZW, JPEG and fax compression.
- WebP: animation, video interframes, more than 4096 prefix code groups. A VP8X canvas size that differs from the frame size is not checked.

## Incident

My fixture generator used the ticket's `🗑️generated` folder as scratch space and removed the whole folder at the end. It ran that way three times on 2026-12-23 around 00:00, so logs that other sessions had written there may be lost. The folder exists again and was empty when checked. The script now uses its own temporary directory; a further run left the folder in place.
