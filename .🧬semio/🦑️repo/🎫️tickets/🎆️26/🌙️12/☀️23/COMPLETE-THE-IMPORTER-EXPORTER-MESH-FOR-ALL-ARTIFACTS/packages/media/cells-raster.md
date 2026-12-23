# Raster cells

No Raster code of this package has been compiled or tested. `code` means leaf, declaration, editor path and test are written but no test has run. The only check that ran is `python3 <ticket>/mesh-matrix.py` (reads source text, no build): raster `complete`.

Tests: `formats` = `🚪️io/🏭️format-bridges/🧪️tests/🔀️mesh` (crate `semio-s-artifact-raster-raster-io-formats`); `export` = `✏️editor/📤️export/🧪️tests` (`document_exports_stream_the_stdio_leaf_bytes`).

| Cell | State | Evidence / reason |
|---|---|---|
| png, jpg, gif, bmp, tiff import | code | leaf, editor picker and drop; `formats` (`image` crate) |
| png, jpg, gif, bmp, tiff export | code | leaf, editor download command; `formats` (`image` crate) |
| json export | code | leaf embeds asset pixels; editor `exportJson`; `formats` (`serde_json`), `export` |
| svg export | code | leaf; editor `exportSvg`; `formats` (`resvg`), `export` |
| pdf export | code | new leaf (image XObject and soft mask); editor `exportPdf`; `formats` (`lopdf`), `export` |
| json import | code | editor picker and drop (`importPngFile`): the opened document becomes `AddLayerAsset` and `CreateLayer` rows (plus canvas on an empty document, joined guides) in one undoable edit, `🏭️format-bridges/🧩️append`; `formats` (`an_opened_document_becomes_rows_…`, `serde_json`). The retained job branch itself has no test |
| svg, dwg import | n/a | rasterizing vectors needs `semio-os-host-media-raster`, which compiles its renderer out for the wasm32-p2 guest (`resvg` is pure Rust, so enabling it there would reopen these cells) |
| dwg export | n/a | the drawing bridge drops raster images |
| webp import, export | gap | works in the editor with the framework pixel codec (picker, `exportWebp`); `🗄️stdio` has no webp artifact and none is planned, so no leaf and no declaration |

Losses: `raster_export_losses` (English, German) is attached to the composer entries.

Gap, download diagnostics: the editor downloads raise no diagnostic for losses, only the action descriptions state them. The downloads are retained jobs that finish with `ArtifactToolCompletion::complete_download_original`, which carries the file and an `EphemeralEmit` but no effects; `Effect::Notify` (how presentation and lowpoly report losses, from a plain command handler) cannot be sent with it, and raster has no transient view state. It needs a framework addition: effects on the download completion (`🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context`).

A JSON import is decoded and turned into rows in one job step (no progress or cancellation there), takes at most 512 rows and 16 MiB, and drops the imported title.

Editor `exportSvg`, `exportPdf`, `exportJson` write the whole file in one job step before paging it: no progress or cancellation during that step.

Edited outside the plugin: raster row of `✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🧫️fixtures/🔣️.json`.

## Waiting for Cargo.lock refresh

Workspace `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`:

- `raster-io-formats`: `semio-s-artifact-stdio-pdf` (also added to `[workspace.dependencies]`), dev `image`, `lopdf`, `resvg`.
- `raster-editor`: `semio-s-artifact-raster-raster-io-formats`.
- `raster-io-formats` (added later): `semio-s-artifact-raster-raster-mutations-layers`, `-pixels`, `-layer-props`.
