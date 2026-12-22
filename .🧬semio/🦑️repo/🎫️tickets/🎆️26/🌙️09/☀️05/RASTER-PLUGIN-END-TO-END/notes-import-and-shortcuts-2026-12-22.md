# Import and shortcuts (2026-12-22)

`X` as in `implementer-brief.md`. Nothing Rust was compiled or run.

## Confirmed

- Only `stdio.png` was declared for import. Confirmed.
- File limit: confirmed, 3,144,704 bytes in source (`MAX_FILE_BYTES`), not 3,070,976. The wasm message is already chunked (32 KiB). The limit comes from the framework's `ImportStaging`: 128 chunks, 4 MiB of base64 per staged action.
- Copy, cut and paste do not reach raster. `📋️clipboard/✂️copy` and `📌️paste` are not mounted by any `mod`, the editor crate does not depend on the clipboard crate, the reserved tool builder handles only `import-media`, raster does not override `clipboard_media_type`. The paste job also calls APIs that do not exist (`reserved_import::import_labels`, `PngIngress::begin_borrowed_bytes`, `advance_clipboard_decoder`, `animated`, `RasterImportJob::advance_decoded_candidate`, `complete_layer_emit`).
- Keybindings: only undo, redo and the tool keys; the framework adds `mod+a` (selects layers, not pixels) and `escape`.

## Changed

- `X/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs`: `PngIngress` also decodes JPEG and the first GIF frame with the framework's resumable decoders, applies JPEG EXIF orientation in chunks, retires the new owners. New Rust test reads `formats.json`.
- `…/🪜️base64/📦️packages/🦀️rust/Cargo.toml`, `🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`, `Cargo.lock`: dependency `semio-framework-pixels-gif`.
- `X/✏️editor/🎮️commands/📥️import-png/`: picker accepts PNG, JPEG, GIF; data URL prefixes; fault texts; `fixture.json` cases and EN/DE label "Import Image" / "Bild importieren"; new `formats.json` and `formats.test.ts`.
- `X/✏️editor/🎞️reserved-import/📂️file/🦀️.rs`: fault text.
- `X/✏️editor/🔌️app-assembly/🦀️.rs`: `import_stdio_kinds` gif, jpg, png; EN/DE labels and description (states upright JPEG and first GIF frame only).
- Same file, for the selection agent:
  - `.command(raster_internal_command("setSelectionRadius", LocalizedLabel::native("Set Selection Radius", "Auswahlradius festlegen"), "selection", ActionKind::View))`
  - `.action_describe("setSelectionRadius", ...)` (EN/DE)
  - `.action_interactive_job("setSelectionRadius", InteractiveJobClassification::Migrated)`

Atomicity is unchanged: mutations are emitted only after a complete decode, so a failed or cancelled import leaves the document as it was.

## Not done

- WebP: the repo has only a lossless (VP8L) decoder, no lossy VP8 decoder. No library added.
- BMP, TIFF: only synchronous stdio decoders exist; running them inside one retained turn would block and allocate outside the grant. They need resumable decode jobs.
- Files of tens of megabytes: the 3 MiB limit is unchanged. Needs framework work: `ImportStaging` must stream chunks to the consumer (or raster must use the paged raw-media path, itself capped at 8 MiB). Decoders also cap at 16,777,216 pixels, so 24 to 50 MP photos are refused at any file size.
- `🧪️tests/animated.json` expects `raster.import.animated-png`; no code implements it (unchanged).
- No shortcut added. None of the requested ones can be bound with static arguments:
  - copy, cut, paste: jobs unmounted and stale (above).
  - delete, duplicate: `DeleteLayer`/`DuplicateLayer` require `layer_id`.
  - select all, deselect, invert: `SelectPixels` requires `layer_id`, size and target.
  - swap colours: there is no background colour in `RasterConfig`.
  - brush size: `SetBrushSize` is absolute only.
  Needed next: commands that resolve the layer from the interaction selection, a relative brush-size step, a secondary colour, and a rebuilt clipboard job; then `.keybinding(...)` lines in app-assembly.

## Tests

- `bun test ./X/✏️editor/🎮️commands/📥️import-png/🧪️tests/formats.test.ts`: 6 pass.
- Untested: all Rust. Check especially the new decode path in `PngIngress` (turn grants, retirement).

## To compile and run

- `semio-s-artifact-raster-raster-import-ingress` tests (includes `original_jpeg_orientation_and_gif_first_frame_match_the_third_party_law`).
- Raster editor crate: `raster_file_picker_imports_png_as_one_undoable_layer`, artifact panel label test, `import-png` tests, wire and action bridge laws (`setSelectionRadius`).
