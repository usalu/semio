# Export BMP, TIFF, GIF, WebP (2026-12-23)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. `P` = `🧰️framework/🔨️modules/🔲️pixels`.

**No Rust was compiled or run.** Names and signatures were checked against their definitions by reading.

## Commands
`exportBmp`, `exportTiff`, `exportGif`, `exportWebp` (wire `export-bmp` ...), EN and DE, no arguments. Same job, factory, banding, progress (`encode-bmp|tiff|gif|webp`), cancel and `raster.export.too-large` refusal as PNG/JPEG. They edit nothing, so there is no undo.

## New crate `semio-framework-pixels-export` (`P/📤️export`)
`ImageExportFormat` and `ImageRowEncoder` over all six formats, plus the progress labels. Writers in `P/{🪟️bmp,🖼️tiff,🎞️gif,🕸️webp}/✍️encode`. Reason: `semio-framework-pixels` is at about 223 KB and the editor crate is nearly full.

- BMP: 32-bit BITMAPV4HEADER with alpha mask, top-down.
- TIFF: RGBA (unassociated alpha), one uncompressed strip. A deflated strip needs its length before the first pixel (the directory offset is written first), which streaming does not have.
- GIF: fixed 6x7x6 colour cube (252 colours), 4x4 ordered dithering, alpha < 128 transparent. One pass, no histogram, no heap. Each encode call (at most 1024 pixels) is one LZW run starting with a clear code; the dictionary is on the stack. Consequences: photographs lose colour accuracy against an adaptive palette, compression is weaker than with a persistent dictionary, and the file bytes depend on the band height (always 256 in the app).
- WebP: VP8L, one fixed 8-bit prefix code, no transforms or back references. The RIFF header needs the size up front, so there is **no compression**.
- stdio's GIF LZW, quantiser and BMP writer work on whole images and live in a plugin, so none was reused.

## Changes elsewhere
- `X/✏️editor/📤️export/` (`🦀️.rs`, `🧵️work/🦀️.rs`, schema, tests, fixture): uses the new crate; `ImageExportWork::of(format)` replaces `new`/`jpeg`/`is_jpeg`. Fixed-size formats are refused after the first band, before encoding.
- `X/✏️editor/🎮️commands/📤️export-formats/` (new), mounted in commands-2; four rows at their own position after `mergeLayers` in the command enum.
- action bridge, app proofs, app assembly (a fold over `EXPORT_FORMAT_COMMANDS`), editor and raster `Cargo.toml`, root `Cargo.toml` member, `📋️build-owners.json`.
- `raster.export.too-large` text no longer advises lowering JPEG quality or simplifying for every format.
- Wire laws (proofs 47 -> 51, commands 59 -> 63) and publication-authority fixture.
- Fixture `stages` had `encode-jpeg`, which the PNG tests that require every stage can never reach; it now lists the PNG stages.

## Tests run (Bun 1.4.2)
- `P/{bmp,tiff,gif,webp}/✍️encode/🧪️tests/🟦️.ts`: 4 pass, 4 skip. With banded files produced by the Python reference: 8 pass. The golden files come from `export-formats-reference-2026-12-23.py` (this folder), not from the Rust; the Rust tests must reproduce them byte for byte.
- `X/✏️editor/📤️export/🧪️tests/🟦️.ts`: 17 pass, 4 skip.
- `X/🧪️tests/📢️fault-notices/🟦️.ts`: 6 pass, 1 fail (`raster.stack.adjustment-unsupported`, `mutation.apply.parameter-type`; not from this work).
- No third-party BMP reader exists in `node_modules` (sharp reads none): the BMP TypeScript test reads the file by the published header layout.

## For the coordinator
1. Update both lock files (root and raster workspace) for the new crate.
2. `repo cargo test -p semio-framework-pixels-export` with `EXPORT_ROWS_ORACLE_OUTPUT=<dir>`, then `bun test` the four format `🟦️.ts` with the same variable.
3. Compile raster editor commands-2, editor commands, editor, fault notices; run the editor export tests with `RASTER_EXPORT_FORMATS_ORACLE_OUTPUT=<dir>` (and the wire laws), then the export `🟦️.ts` with the same variable.
4. Re-run describe: `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` lists commands.

## Limits and risks
- BMP, TIFF and WebP are refused above about 6.2 megapixels (32 MiB base64 download cap).
- Editor crate: 261,698 of 262,144 source bytes by my own count of mounted non-test files; the editor commands crate counted about 265 KB, above the limit, before and after (my count may differ from admission's). commands-2 is at or near 32 files.
- Another session was adding transform commands to the same enum and wire laws at the same time; its own counts in the wire laws were not yet updated, so the two count assertions need its additions on top.
- Not offered: compressed TIFF or WebP, adaptive GIF palette, any option arguments. No timed large export for these formats.
