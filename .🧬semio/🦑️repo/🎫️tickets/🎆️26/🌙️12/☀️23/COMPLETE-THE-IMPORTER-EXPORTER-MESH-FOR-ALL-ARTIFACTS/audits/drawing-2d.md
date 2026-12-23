# 🔍️ 2D importer/exporter mesh audit (read-only)

Scope: `✏️s/🔌️plugins/` artifacts drawing (🖍️draw), layout (📏️layout), note (🗒️note), generation2d (🌀️procedural), gismap (🌍️gis), raster (🖨️raster). Target matrix from `plan.md`. Nothing in the source tree was edited or built. Leaf sizes, mount status and stub markers come from `packages/audit-2d/leaves.py`. Cells marked "not checked" were not inspected.

Definitions used below:
- Impl: `real` = the leaf or route produces output from the snapshot; `thin` = a few lines that delegate to another crate or route; `stub` = placeholder behaviour; `missing` = no leaf or no code.
- Declared: whether the format is in `import_stdio_kinds()` / `export_stdio_kinds()` of that artifact's `🚪️io/🦀️.rs`.
- Reachable: whether a user can pick the format in the editor (file open, drop, or export choice).
- Mounted: whether a `#[path]` or `use` in the artifact tree reaches the leaf (text scan, so only a hint).

## 1. 🖍️ drawing (`🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`)

Declared: no `import_stdio_kinds`/`export_stdio_kinds` in `🚪️io/🦀️.rs` (lines 6-7 say they were deleted). Declared = n for every cell.

| Cell | Impl (file) | Declared | Reachable (file:line) | Tests | Silently dropped |
|---|---|---|---|---|---|
| import svg (IE target) | real: `📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs` (910 lines) plus `↗️transform`, `🛤️path`, `🎨️style`, `📢️report`, `🧾️source` | n | y: `✏️editor/🎮️commands/📥️import-svg/🦀️.rs:12` (`accept: image/svg+xml,.svg`, `importSvg`) | unit + fixtures: `📄️document/🧪️tests`, `↗️transform/🧪️tests`, `🛤️path/🧪️tests` | Reported, not silent: `📢️report` lists dropped kinds (clip-path, mask, filter, pattern, marker, gradients, fonts, images, external refs, animation). Other drops not checked |
| import dxf | missing (no leaf under `📥️import/🧩️deserializers`) | n | n | none | n/a |
| import dwg | missing | n | n | none | n/a |
| import pdf | missing | n | n | none | n/a |
| import json | thin: `📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (46 lines), mounted | n | not checked (`load-document-json` accept not read) | none in leaf | not checked |
| import png/jpg | not a stdio leaf: `✏️editor/🎮️commands/📥️import-image/🦀️.rs:19` inserts raster image (`image/png,image/jpeg`) | n | y | `📥️import-image/🧪️tests` | not checked |
| export svg | real: `📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` (22 lines, thin) → `🧵️write/🦀️.rs` (324 lines, real encoder) | n | y: `✏️editor/🎮️commands/📤️export-document/🦀️.rs:36`; manifest option at `🛂️manifest/🦀️.rs:548-559` (png, pdf, svg, dxf, dwg, txt) | `🧵️write/🧪️tests` (unit) | not checked (Lossy by declaration) |
| export png | thin: `📷️png/🔖️1.2/✳️any/🦀️.rs` (19 lines) → `📦️owned` factory `PNG_FACTORY` (`📤️export/📦️owned/🦀️.rs:305`) | n | y (manifest option "png") | `📦️owned/🧪️tests/🖼️demo-default`, `🐘️pdf-scale` (not read) | not checked |
| export pdf | real: `📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs` (563 lines), thin leaf 22 lines | n | y (manifest option "pdf"; default format `DEFAULT_EXPORT_FORMAT` pdf, `export-document/🦀️.rs:9`) | `🧵️write/🧪️tests`, `🔮️oracle/🟦️.ts`, `owned.test.ts` | not checked |
| export dxf | thin: `📐️dxf/🔖️r12/✳️any/🦀️.rs` (19 lines) → `DXF_FACTORY` (`owned/🦀️.rs:307`) | n | y (manifest option "dxf") | `📦️owned/🧪️tests` (not read) | not checked |
| export dwg | thin: `🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` (19 lines) → `DWG_FACTORY` (`owned/🦀️.rs:308`) | n | y (manifest option "dwg") | `📦️owned/🧪️tests` (not read) | not checked |
| export json | thin: `🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (30 lines), mounted | n | y: `export-document` format table (`🎮️commands/📤️export-document/🦀️.rs:41`) and manifest option (`🛂️manifest/🦀️.rs:559`) | none in leaf | not checked |
| export txt | thin: `🔤️txt/🔖️utf-8/✳️any/🦀️.rs` (19 lines) → `TXT_FACTORY` | n | y (manifest option "txt") | not checked | not checked |

Drawing notes: the svg import path is the most complete cell in the whole set. `export-document` writes through the `owned` factories. `owned/🧪️tests` contains a `serializer-ids` test and a `pdf-scale` test, which are not read.

## 2. 📏 layout (`📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`)

Declared: import `dwg, dxf, json, svg, pdf, step, idml`; export `dwg, dxf, json, png, svg, pdf, step, idml` (`🚪️io/🦀️.rs:11-16`).

| Cell | Impl (file) | Declared | Reachable (file:line) | Tests | Silently dropped |
|---|---|---|---|---|---|
| import svg | thin: `📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` (4 lines) → `layout_import_sources_from_format("svg", …)` (`🚪️io/🦀️.rs:105`) returns a source plan, not a snapshot | y | n: `📂️import-file` takes card media only (`📂️import-file/🦀️.rs:30`); `interchange::import_document` has no caller outside tests | `🔀️interchange/🧪️tests` (not read) | not checked |
| import dxf | thin leaf (4 lines), same route as svg | y | n | as above | not checked |
| import dwg | thin leaf (4 lines), same route; kinds say `stdio.dwg` but the leaf dialect is `ac1018` | y | n | as above | not checked |
| import json | thin: `📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (8 lines), mounted | y | n | none in leaf | not checked |
| import pdf | missing (no leaf); composition returns `layout.import.retained-preparation-required` (`🚪️io/🦀️.rs:52`) | y | n | none | n/a |
| import idml | missing (no leaf) | y | n | none | n/a |
| import step | leaf file exists `🔀️interchange/📐️step/📥️import/🦀️.rs` (1 line, not read) | y | n | none | n/a |
| export svg | missing Rust leaf: only `🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🟦️.ts` exists. Real encoder: `compose_page_projection` → `layout_snapshot_to_format` (`🚪️io/🦀️.rs:87`, registry at `:~190-220`) | y | y: `✏️editor/🎮️commands/🎨️export-svg/🦀️.rs` | `📐️vector-scene/🧪️tests` (not read) | not checked |
| export png | missing Rust leaf (TS only). Registry → `layout_snapshot_to_format("png")` | y | y: `🌄️export-png/🦀️.rs` | `📕️pdf-structure` etc. not for png | not checked |
| export dxf | missing Rust leaf (TS only). Registry → `layout_snapshot_to_format("dxf")` | y | y: `📏️export-dxf/🦀️.rs` | not checked | not checked |
| export dwg | missing Rust leaf (TS only). Registry dialect is `s.stdio.dwg@ac1024`, but the kinds list and the import leaf use `ac1018` (`🚪️io/🦀️.rs` ~line 223, `EXPORT_DWG_DIALECT`) | y | y: `🖊️export-dwg/🦀️.rs` | not checked | not checked |
| export json | real: `🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (9 lines), tests `🧪️tests/🔬️unit` | y | not checked (no json command in `🎮️commands` list; may be inside `export-package`) | unit (`🧪️tests/🔬️unit/🦀️.rs`), mounted | not checked |
| export pdf | no leaf; `compose_binary_interchange("pdf")` → `interchange::export_document` | y | y: `📕️export-pdf/🦀️.rs` (tests `📕️export-pdf/🧪️tests/🔬️unit`) | `📕️pdf-structure`, `📕️streamed-images-and-unicode` (not read) | not checked |
| export step | no Rust leaf; `interchange::export_document("step")` | y | y: `📐️export-step` | `📐️export-step/🧬️schema` only | not checked |
| export idml | no Rust leaf; `interchange::export_document("idml")` | y | y: `📚️export-idml` | `📚️export-idml/🧬️schema` only | not checked |

Layout notes: the layout Rust export leaves are present for json only. The other formats are served by registry closures in `🚪️io/🦀️.rs` that bypass the leaf tree. The registry comment says "wrap the EXISTING leaves", which is not true for svg, png, dxf, dwg. The import route is dead from the user's side (`import-file` only takes card media).

## 3. 🗒️ note (`🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`)

Declared: import and export `dwg, dxf, json, pdf, png, svg` (`🚪️io/🦀️.rs:40-45`). Registration in `🚪️io/🦀️.rs:~400-415` (`deserializer_entry` / `serializer_entry`).

Editor: the only file/download command is `saveDownload` (`✏️editor/🎮️commands/💾️save-download/🦀️.rs:14`), which emits `DownloadMediaExport` for the native DSL. No `RequestFileOpen` and no format choice exist anywhere in `✏️editor`. So every import and export cell is reachable = n.

| Cell | Impl (file) | Declared | Reachable | Tests | Silently dropped |
|---|---|---|---|---|---|
| import svg | **stub**: `📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` (46 lines, `stub=1`). It takes the first 512 chars of raw XML into one text block; no scene parse. Fidelity `Lossy` | y | n | none | Everything except the first 512 characters |
| import dxf | real/thin: `📐️dxf/🔖️r12/✳️any/🦀️.rs` (53 lines), not read | y | n | none | not checked |
| import dwg | thin: `🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` (29 lines), not read; `:298` builds a note from `drawing.entities` | y | n | none | not checked |
| import pdf | thin: `📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs` (49 lines), not read; `lopdf` is a dev dependency of `🔮️oracles` | y | n | none | not checked |
| import png | thin: `📷️png/🔖️1.2/✳️any/🦀️.rs` (58 lines), not read | y | n | none | not checked |
| import json | thin: `🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (29 lines), not read | y | n | none | not checked |
| export svg | thin: `🎨️svg/🔖️1.1/✳️any/🦀️.rs` (24 lines); `NoteIntoSvg` registered at `io/🦀️.rs:409` | y | n | none | not checked |
| export dxf | thin (35 lines), not read | y | n | none | not checked |
| export dwg | thin (29 lines), not read | y | n | none | not checked |
| export pdf | thin (45 lines, `🧱️pdf-page-text`), not read | y | n | none | not checked |
| export png | thin (31 lines), not read | y | n | none | not checked |
| export json | thin (22 lines), not read | y | n | none | not checked |

Note: `🔮️oracles` depends on `lopdf` and on the drawing/markup/document test oracles (`🔮️oracles/📦️packages/🦀️rust/Cargo.toml`). That is the only third-party oracle found in the six artifacts' own folders. Whether it covers note leaves was not checked. The import svg leaf is wired into `io/🦀️.rs:410`, but the text scan could not link the other leaves to a `#[path]`. Their mount status is unverified.

## 4. 🌀 generation2d (`🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`)

Declared: import `json, txt` (`🚪️io/🦀️.rs:6-8`); export `dxf, json, pdf, png, svg, txt` (`:13-15`). The comment at `:9` says dwg is owned by generation3d.

| Cell | Impl (file) | Declared | Reachable (file:line) | Tests | Silently dropped |
|---|---|---|---|---|---|
| import svg | not a leaf here. Route: `importDrawingRequest` → `📥️drawing-import/🦀️.rs` (retained, step-wise) → `semio_s_artifact_procedural_2d_io::import::drawing` / `🖊️drawing/🦀️.rs` (drawing importers) | **n (stale kinds)** | y: `✏️editor/🎮️commands/📂️import-drawing-request/🦀️.rs:15,22-24` (`.svg,.dxf,.dwg,.pdf`) | `🧪️tests/📨️drawing-readback` (not read) | not checked |
| import dxf | same route as svg | n | y | as above | not checked |
| import dwg | same route as svg | n | y | as above | not checked |
| import pdf | same route as svg | n | y | as above | not checked |
| import json | thin: `📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (24 lines), mounted | y | not checked (no picker for json found) | none in leaf | not checked |
| import txt | thin (10 lines), mounted | y | not checked | none in leaf | not checked |
| export svg | writer in `🚪️io/📤️export/🗂️formats/🦀️.rs:52` (`SvgWriter`), which calls the semio drawing bridge; the svg leaf `🧵️serializers/.../🎨️svg/...` (209 lines) is mounted but not used by the formats table | y | y (`export-document` format id `svg`) | `📤️svg-file/🧪️tests`, `📤️svg-file/👣️steps/🧪️tests` | not checked |
| export pdf | `PDF_EXPORT` (`formats.rs:55`) → `semio-s-artifact-procedural-generation2d-pdf-export` (separate crate). Leaf `📖️pdf/🔖️1.4/✳️any/🦀️.rs` is **not mounted** (scan: 0 refs) | y | y (`formats.rs`) | leaf has `🧪️tests` (not read) | not checked |
| export png | writer in `formats.rs:58` → semio drawing bridge; leaf `📷️png` mounted (26 lines) but not on this path | y | y | not checked | not checked |
| export dxf | writer in `formats.rs:61` → semio drawing bridge; leaf `📐️dxf` mounted (26 lines) but not on this path | y | y | not checked | not checked |
| export json | leaf `🔣️json` (21 lines, mounted); not in the `formats.rs` table | y | n | none | not checked |
| export txt | leaf `🔤️txt` (9 lines, mounted); not in the `formats.rs` table | y | n | none | not checked |

Generation2d notes: the import side is the largest gap in the set. svg, dxf, dwg and pdf are imported by the editor, but they are not declared and they do not use leaves. The export side produces files through the stdio drawing bridge, so the export leaves are not what the editor runs.

## 5. 🌍 gismap (`🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`)

Declared: import `dwg, dxf, json, txt` (`🚪️io/🦀️.rs:3-5`); export `dwg, dxf, json, pdf, png, svg, txt` (`:8-10`).

Editor: no `RequestFileOpen` in `🗺️gismap/…/✏️editor` (grep). The only export is `📤️map-export/🦀️.rs` with tool `export-media:map:out`, lane `HostOnly` (`:20-22`), 39 lines. Its format choice was not traced.

| Cell | Impl (file) | Declared | Reachable | Tests | Silently dropped |
|---|---|---|---|---|---|
| import dwg | **broken reference**: `io/🦀️.rs:51` calls `…import::deserializers::artifacts::dwg::v_ac1018::any::deserialize_bytes`, but no `dwg` leaf exists under `gismap/…/io/📥️import` | y | n | none | n/a |
| import dxf | thin: `📐️dxf/🔖️r12/✳️any/🦀️.rs` (15 lines), not mounted by scan | y | n | none | not checked |
| import json (GeoJSON-specific `🌍️geojson`) | real-looking: 121 lines, not mounted by scan | y | n | none | not checked |
| import json (generic) | thin 18 lines | y | n | none | not checked |
| import txt | thin 15 lines | y | n | none | not checked |
| export svg | thin 14 lines, not mounted by scan | y | n (HostOnly lane) | none | not checked |
| export dxf | thin 15 lines, not mounted by scan | y | n (HostOnly lane) | none | not checked |
| export pdf | 51 lines, `🧪️tests/` present, not mounted by scan; the io-root comment says the pdf route is composed at `semio-s-artifact-gis-gismap-pdf-export` | y | n (HostOnly lane) | `🧪️tests/🔬️unit` (not read) | not checked |
| export png | thin 14 lines, not mounted by scan | y | n (HostOnly lane) | none | not checked |
| export json | thin 17 lines, not mounted by scan | y | n (HostOnly lane) | none | not checked |
| export geojson | 77 lines, not mounted by scan | (under json) | n | none | not checked |
| export txt | thin 14 lines, not mounted by scan | y | n (HostOnly lane) | none | not checked |
| export dwg | missing (no leaf); declared | y | n | none | n/a |

GeoJSON for terrain is a different path: `🌍️gisterrain/…/🚪️io/📝️text/🌍️geojson/🦀️.rs` (its own leaf, outside the mesh folders). It is reachable through `gisterrain/…/🎮️commands/🌍️geojson/🦀️.rs:19,74` (import and export). It does not go through the gismap leaves.

## 6. 🖨 raster (`🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`)

Declared: import `bmp, dwg, gif, jpg, json, png, svg, tiff` (`🚪️io/🦀️.rs:18-20`); export `bmp, gif, jpg, json, png, svg, tiff` (`:25-27`). `pdf` and `dwg` export are excluded on purpose, because the drawing bridges drop `DrawNode::Image` (`:21-24`).

Editor import: `importPngFile` with `accept` `image/png,image/jpeg,image/gif,image/bmp,image/tiff,image/webp,.png,.jpg,.jpeg,.gif,.bmp,.tif,.tiff,.webp` and `read_as: dataUrl` (`✏️editor/🎮️commands/📥️import-png/🦀️.rs:16`).

Editor export: `exportPng` / `exportJpeg` (`📤️export-png`, `📤️export-jpeg`) and `EXPORT_FORMAT_COMMANDS` for BMP, TIFF, GIF, WebP (`📤️export-formats/🦀️.rs:9-13`). The export job maps them to `ImageExportFormat` (`✏️editor/📤️export/🦀️.rs:315-318`).

| Cell | Impl (file) | Declared | Reachable | Tests | Silently dropped |
|---|---|---|---|---|---|
| import png | thin 12 lines, mounted | y | y (`import-png` accept, `:16`) | `✏️editor/🎮️commands/📥️import-png/🧪️tests/drop.test.ts`, `🦀️.rs` | not checked |
| import jpg | thin 14 lines, mounted | y | y (accept includes `image/jpeg`) | as png (not per format) | not checked |
| import gif | thin 15 lines, mounted | y | y (accept) | as above | not checked |
| import bmp | thin 14 lines, mounted | y | y (accept) | as above | not checked |
| import tiff | thin 14 lines, mounted | y | y (accept) | as above | not checked |
| import svg | thin 19 lines, mounted | y | **n** (not in accept) | `io/🧪️tests` (not read) | n/a |
| import json | thin 24 lines, mounted | y | **n** | not checked | n/a |
| import dwg | thin 14 lines, mounted | y | **n** (not in accept) | `io/🧪️tests/🔬️dwg-import` (not read) | n/a |
| import webp | **no leaf, not declared**; reachable through the accept string and the picker | n | y | not checked | not checked |
| export png | thin 14 lines, mounted → `RASTER_IMAGE_EXPORT_CONTRACT` (`media_export`) | y | y (`📤️export-png`) | `📤️export/🧪️tests` (not read) | not checked |
| export jpg | thin 14 lines, mounted | y | y (`📤️export-jpeg`) | as above | not checked |
| export bmp | thin 14 lines, mounted | y | y (`exportBmp` → `ImageExportFormat::Bmp`, `📤️export/🦀️.rs:315`) | as above | not checked |
| export tiff | thin 14 lines, mounted | y | y (`exportTiff`) | as above | not checked |
| export gif | thin 19 lines, mounted | y | y (`exportGif`, 252-colour GIF with dithering) | as above | not checked |
| export svg | thin 7 lines, mounted | y | **n** (no svg export command) | none | n/a |
| export json | thin 19 lines, mounted | y | **n** | none | n/a |
| export webp | **no leaf, not declared**; the job encodes it with `ImageExportFormat::Webp` (`📤️export/🦀️.rs:318`) | n | y (`exportWebp`) | not checked | not checked |
| export pdf | missing by design (plan requires pdf E) | n | n | n/a | n/a |

Raster export: the `export-bmp/tiff/gif/webp` handlers in `📤️export-formats/🦀️.rs:20-46` return `raster.export-job-required`. Those are not the live path; the job in `✏️editor/📤️export` is.

## 7. Broken, unmounted, or stale

- Gismap: the io root calls `dwg::v_ac1018` (`io/🦀️.rs:51`) but no leaf exists. All 11 gismap leaves show `mounted=0` by the text scan, so their mount was not confirmed.
- Generation2d: `📖️pdf` export leaf is not mounted (scan `mounted=0`). Its live pdf route is a separate crate.
- Layout: Rust export leaves for svg, png, dxf and dwg are missing (only `.ts`). Import pdf and idml leaves are missing. Layout registry gives `dwg` as `ac1024` while the kinds list and the leaf say `ac1018`.
- Note: all 12 leaves are unreachable. The mount scan could not link them; only `import svg` is confirmed at `io/🦀️.rs:410`.
- Drawing: no kinds lists at all. Export offers seven formats in the editor (png, pdf, svg, dxf, dwg, txt, json at `🛂️manifest/🦀️.rs:553-559`); the leaves for txt, dxf, dwg and png are thin wrappers over the `owned` factories, not checked.
- Raster: WebP import and export run through the picker and the editor job, with no leaf and no declaration. Raster's `import-png` accept excludes svg, json and dwg, which are declared.
- Stale kinds: generation2d import (svg/dxf/dwg/pdf are imported but not declared); gismap export lists dwg with no leaf; layout import lists pdf, step and idml, and only step has a file.

## 8. Ranked gap list

1. Note: no import or export cell is reachable in the editor. The svg import leaf is a stub that keeps 512 characters of raw XML. (`note/…/io/🦀️.rs:40-45`, `✏️editor/🎮️commands/💾️save-download/🦀️.rs:14`)
2. Layout: the document import route is dead. `import-file` takes card media only, and `interchange::import_document` has no caller outside tests. The dxf, dwg and svg leaves return source plans that nothing consumes. pdf and idml import leaves are missing. (`layout/…/io/🦀️.rs:61,105`, `📂️import-file/🦀️.rs:30`)
3. Layout export: Rust leaves for svg, png, dxf and dwg are missing; the registry bypasses the leaf tree. The dwg dialect is `ac1024`, not `ac1018`. (`layout/…/io/🦀️.rs` registry near `EXPORT_DWG_DIALECT`)
4. Gismap: no editor import for any format, so GeoJSON, DXF, JSON and TXT import are unreachable. Export runs only through a HostOnly lane. The dwg import reference has no leaf. (`gismap/…/io/🦀️.rs:51`, `📤️map-export/🦀️.rs:20-22`)
5. Generation2d: svg, dxf, dwg and pdf import are reachable but undeclared, and they run through the drawing importers, not leaves. Export writes through the stdio drawing bridge (`formats.rs`), so the export leaves are not used. The pdf export leaf is unmounted. (`📂️import-drawing-request/🦀️.rs:15`, `io/📤️export/🗂️formats/🦀️.rs:52-61`)
6. Drawing: no kinds lists at all (declared = n for all 14 cells). dxf, dwg, txt and pdf import leaves are missing, so only svg import is real. json export is reachable in the editor. (`drawing/…/io/🦀️.rs:6-7`, `🛂️manifest/🦀️.rs:553-559`)
7. Raster: WebP import and export have no leaf, are not declared, and run outside the mesh (`📤️export/🦀️.rs:318`, `📥️import-png/🦀️.rs:16`). svg and json export and svg, json and dwg import have no editor path. pdf export is missing by design, though the plan requires pdf E.
8. Tests and oracles: only the note `🔮️oracles` package depends on a third-party library (`lopdf`). The note, gismap-geojson and generation2d leaves have no test folders. Round-trip coverage for the mesh as a whole was not checked.
9. Dropped data: the only verified drop report is the drawing svg import (`📢️report`). Other leaves were not checked for text, layers, colours, line widths, curves or units. The gismap-geojson and gisterrain geojson paths are separate implementations.
10. Stale declarations: generation2d, gismap, layout and raster kinds lists disagree with real reachability (see section 7). Each list needs to match what the leaves and editor actually do.

Not checked: the English and German labels for each option, the full body of most thin leaves, the owned serializer tests in drawing, and the registry closures in gismap and generation2d beyond the lines cited.
