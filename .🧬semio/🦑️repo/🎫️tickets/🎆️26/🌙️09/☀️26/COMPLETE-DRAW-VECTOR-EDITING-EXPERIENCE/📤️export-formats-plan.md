# 📤️ New export formats and several scales: decisions and edit map (2026-12-22)

## Open first

- **Superseded by `📤️plan-export-route.md`** (exact edits, new modules). Corrected below from the code on 2026-12-23.
- `serializer-ids.test.ts` is stale and should fail today: the struct's `id:` field was removed on purpose (commit `934560b5ec91`). Repair is in the route plan.
- Still unchecked: tests of `E/🚪️io-commands`, manifest snapshots, TypeScript io tests.

## Decisions

| Question | Decision |
| --- | --- |
| Several files from one command | One command publishes one download. More than one file becomes one `.zip`, stored entries, written with stdio's streaming ZIP writer moved to `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🧵️stream` (draw gets no stdio artifact dependency). |
| Size | 32 MiB (`ARTIFACT_SEGMENTED_DOWNLOAD_TOTAL_BYTES`) counts base64 pages, so a file or archive is at most 24 MiB (`RAW_OUTPUT_LIMIT`); refused before the file that would exceed it is added. |
| JPEG | Framework `JpegRowEncoder` (`🔲️pixels/📸️jpeg/✍️encode`, resumable, 16 units per call, quality 1 to 100, flattens over an opaque background). Already compiled in `semio-framework-pixels`, which the export crate depends on, so no new Cargo line. |
| WebP, GIF | New framework encoders, see `🗜️raster-encoders.md`. They take the RGBA pixels where `PngEncodeJob` takes them today. |
| EPS | Vector writer beside the PDF writer, see `📜️eps-export.md`. |

## Where a format or option is named

| File | Anchor | Change |
| --- | --- | --- |
| `E/🎮️commands/📤️export-document/🦀️.rs` | `pub scale: Option<f64>,` and `impl Default for ExportDocument` | `scales`, `quality` |
| same, `🧬️schema/🔣️.json` | `"format":{"enum":["png","pdf","svg","dxf","dwg","txt","json"]}` | formats, `scales`, `quality` |
| same, `🟦️.ts` | `this.encoder=new PngEncodeJob(` ; `export type DrawingPngOptions=` | encoder by format |
| same, `🧵️export/🦀️.rs` | `"png" => ("s.stdio.png", "1.2", "image/png"),` ; `fn options` ; `&[self.stem, ".", self.format]` ; `CompleteDownload { download, ephemeral` | media rows, options, names per scale, one serializer job per scale, bundle |
| `S/🚪️io/📤️export/📦️owned/🦀️.rs` | `pub struct ExportOptions{` ; `let mask=match key.as_str(){` with `entries.len()<=5` ; `if !["png","svg","pdf","dxf","dwg","txt","json"].contains(` ; `let expected=match format{` ; `pub const PNG_FACTORY:` ; `"encode"=>{` ; `admit_png_encoder` | options, allow list, dialect, factory, encoder choice |
| `S/🚪️io/📤️export/🦀️.rs` | `pub mod png {` | one module per format |
| `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/` | folder `📷️png/🔖️1.2/✳️any` as pattern | dialect folder per format |
| `S/🚪️io/🟦️.ts` | `const PNG = parseDialectCoordinate("s.stdio.png@1.2/*");` | coordinate and row per format |
| `E/🛂️manifest/🦀️.rs` | `bounded_catalog("exportDocument"` ; `ActionArgOption::new("png"` | options, EN and DE descriptions, `scales`, `quality` |
| `E/🧾️bounded-commands`, `E/🔏️proof-catalogs`, `E/🚪️io-commands` | `exportDocument` | none, they name no format |

Closed lists that must grow: `📦️owned/🧪️tests/serializer-ids.{json,test.ts}` (count 7), `📦️owned/🧪️tests/🦀️.rs` (format arms), `E/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs` (`for (format, extension, media, magic) in`), `E/🧪️tests/🌉️args-bridge/{🦀️.rs,🔣️host-actions.json}`.
