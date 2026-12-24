# 🖨️ raster: conversion edges

Status: written and reviewed by reading only. **Nothing was compiled or run**; every test below is not run.

## Edges

| From -> into | Fidelity | Rows | Diagnostics (typed, `en | de`) |
|---|---|---|---|
| `s.raster.raster@1/*` -> `s.stdio.semio@v1/image` | Lossy | `serializer_entry` | layers-flattened, hidden-layers-dropped, editable-content-rasterized, asset-metadata-dropped, asset-frames-dropped, layer-properties-dropped, outside-canvas-clipped, canvas-origin-dropped, guides-dropped (prefix `raster.image.`) |
| `s.stdio.semio@v1/image` -> `s.raster.raster@1/*` | Lossy | `deserializer_entry` | bit-depth-reduced, frames-dropped |

- Export composites the visible layers over the canvas into one RGBA8 frame. A document that is one untouched image layer hands back that layer's image unchanged (alpha, RGB under alpha 0, delay, ICC, metadata).
- Import: one canvas-centred pixel layer per frame, the first visible, the others hidden; each asset keeps delay, ICC, colorspace and metadata. At most 64 frames (asset map capacity). Metadata `title` <-> document title.
- 16 bit: named loss. The image hub holds RGBA8 only; png -> image scales to nearest 8 bit, and import reports `raster.image.bit-depth-reduced`.
- Cancellation: checkpoint between composite turns. No progress events.
- Payloads: the raster side is the raster snapshot pack with embedded asset images. `RasterDocumentOwner` retires the document after each hop, because `RasterSnapshot` panics on a bare drop of a populated asset map.

Files:
- `🚪️io/🧿️image-hub/🦀️.rs` (new), its `🧪️tests/🦀️.rs` and `🧪️tests/🧫️fixtures/🔣️.json` (new)
- `🚪️io/🏭️format-bridges/🦀️.rs` and its `📦️packages/🦀️rust/Cargo.toml` (mounts, dependencies; `png` as third-party writer)
- `🚪️io/🧩️composite-and-media/🦀️.rs` (`raster_view_bounds`, `raster_composite_image_with`)
- `🚪️io/🟦️.ts` (descriptor mirror)
- `🌎️hub/🧩️compositions/🖨️raster/🦀️.rs` (`io_register` in `plugin()`, as `stdio.ifc` does; raster still uses the composer-based declaration)

## import-png-file

No code change. By reading, `importPngFile` is routed to the retained factory (`✏️editor/🖥️app/🦀️.rs`, `file_import::build`, `🎞️reserved-import/📂️file`). The `Err("raster.import.requires-retained-work")` in `📥️import-png/📄️file` is the non-retained `handle` that no app dispatch reaches, the same convention as other retained commands. The audit's "always errors" is therefore not confirmed; the tests below decide it.

## Test commands (not run)

```
repo cargo --configuration=prototype --store=shared -- test -p semio-s-artifact-raster-raster-io-formats --lib image_hub
repo cargo --configuration=prototype --store=shared -- test -p semio-s-artifact-raster-raster-editor-layer-tests raster_file_picker
repo cargo --configuration=prototype --store=shared -- test -p semio-s-artifact-raster-raster-editor-layer-tests raster_refused_file_import
repo cargo --configuration=prototype --store=shared -- check -p semio-hub-raster --lib
```

Earlier attempts: the test run ended after 31 min waiting for a build lane, a check timed out in the capacity queue, a second check was cancelled. Blocker `g1-m17-351`.

## Open

- Compile and all tests above.
- The `Lossy` round trip test asserts exact equality for a single-layer 8 bit image; the composite path (several or changed layers) has no pixel oracle beyond the single visible frame case.
- TS mirror has no parity test (the raster package has no runner for one) and was not type-checked.
- Committed descriptor `🌎️hub/🧩️compositions/🖨️raster/🧩️component` not regenerated: it lacks the two `s.stdio.semio` rows.
- raster -> png/jpg/... through the graph needs the image hub's file format edges as `IoEntry` rows (hubs-media). Until then the direct composer converters stay; they were not changed.
- Other imports (png, jpg, gif, bmp, tiff, svg, dwg, json composers) are unchanged and outside the graph.
