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

# Round 2: file limit, clipboard, commands, shortcuts

This section replaces "Not done" above where they differ. Nothing Rust was compiled or run.

## Confirmed

- Clipboard cause: the copy and paste jobs were mounted by no `mod`, paste called APIs that were never committed, raster lacked `clipboard_media_type` and the reserved-tool routing, and paste would have refused the integer-array `packBytes` the shell sends.
- `importPngFile` declares `commands::import_png::MAX_PAYLOAD_BYTES` through `import_maximum_bytes` (`🖥️app`).

## Changed (`X` = subset folder)

- `X/✏️editor/🎮️commands/📥️import-png/`: `MAX_FILE_BYTES` 16 MiB, `fixture.json`. `X/🧬️schema/📢️fault-notices`: refusal text EN/DE (16,777,216 bytes), new `raster.selection.one-layer-required`; its fixture.
- `X/✏️editor/📋️clipboard`: `🦀️.rs` mounts copy/paste and routes them (`admit`); copy and paste jobs generic over the app, paste rewritten on `Base64Ingress`/`PngIngress`; cut with no pixel selection deletes the layer; `🖼️system-png` accepts a byte array; Cargo dependencies; new `🧪️tests/coverage.test.ts`.
- `X/✏️editor/🖥️app`: clipboard media type, reserved-tool routing, proofs.
- `X/✏️editor/🎞️reserved-import/🪜️base64`: candidate builder takes a name and a transform.
- `X/✏️editor/🎚️config` (with schema leaves and tests): `secondaryColor`.
- `X/✏️editor/🎮️commands`: `deleteSelection`, `duplicateSelection`, `selectAllPixels`, `deselectPixels`, `invertPixelSelection`, `increaseBrushSize`, `decreaseBrushSize`, `swapColors`, `setSecondaryColor`, in `commands-2`; `🧵️retained-commands`, `🔁️action-bridge`.
- `X/✏️editor/🔌️app-assembly`: the nine commands EN/DE and the shortcuts; new `🧪️tests/` (shared shortcut table).
- Tests and fixtures: `🧹️delete-selection/🧪️tests/`, wire-and-action-bridge laws (36 retained tools, 46 proofs, 47 commands), publication-authority fixture.
- `Cargo.lock`: clipboard, editor and `commands-2` edges.

## Shortcuts (`mod` is Cmd on macOS, Ctrl on Windows/Linux)

| Keys | EN | DE |
| --- | --- | --- |
| mod+c / mod+x / mod+v | Copy / Cut / Paste | Kopieren / Ausschneiden / Einfügen |
| Delete, Backspace | Delete | Löschen |
| mod+j | Duplicate Selected Layer | Ausgewählte Ebene duplizieren |
| mod+a | Select All Pixels | Alle Pixel auswählen |
| mod+d | Deselect Pixels | Pixelauswahl aufheben |
| mod+shift+i | Invert Pixel Selection | Pixelauswahl umkehren |
| ] / [ | Larger / Smaller Brush | Pinsel vergrößern / verkleinern |
| x | Swap Colors | Farben tauschen |

Text-field suppression is the shells' behaviour; it was not tested here.

## Not met

- PNG to or from the operating system clipboard: the shell reads and writes text only. Framework work.
- Copy of group and adjustment layers; layer name, opacity, blend mode and mask are not carried by the fragment; a pasted layer is not selected automatically.
- Paste accepts a PNG of about 1.26 MB at most (`CLIPBOARD_PNG_MAX_BYTES`).
- A pixel selection on another layer refuses copy.
- No Rust test drives copy, cut or paste through the app, so one-step undo and "failed paste leaves the document unchanged" are by construction (one emission, emitted only after a full decode) and untested.
- `raster-editor` was already above the 262,144 byte budget; the routing and declarations add a few KB.

## Tests run

Bun 1.4.2: shortcuts 2, delete-selection 2, and clipboard coverage + config + import formats + pixel limit + fault notices 39; all pass.
