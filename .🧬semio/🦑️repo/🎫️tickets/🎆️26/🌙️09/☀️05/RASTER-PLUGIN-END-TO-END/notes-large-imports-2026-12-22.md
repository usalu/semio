# large-imports, 2026-12-22

## Result

The goal (50 megapixel, 64 MB) is NOT reached. Ordinary camera photos above 3,144,704 bytes are still refused until the owner of `🎮️commands` raises one constant (below). What landed: the framework staging limit is now declared per action, raster follows its command's own extent, and the file-size and pixel refusals name their numbers in EN and DE.

## Confirmed

- File limit: 128 chunks x 32 KiB = 4 MiB of base64 per staged run (`🎞️media-jobs`), raster's `MAX_FILE_BYTES` = 3 MiB - 1 KiB sits just under it. It protects guest memory held by unfinished picks (2 runs per instance); the 32 KiB chunk is half the 64 KiB contiguous-request ceiling.
- Pixel limit: `MAX_IMAGE_PIXELS` = 16,777,216, shared by the decoders (PNG, JPEG, GIF hard-check it), PNG encoder, editing, compositing and raster's mounted policy. It protects the single 64 MiB capacity grant of one RGBA buffer and the 512 MiB wasm32 linear memory.

## Why 50 megapixels / 64 MB does not fit (from reading; nothing measured)

- wasm32 guest memory maximum: 512 MiB.
- RGBA of 50 MP = 200,000,000 bytes = 190.7 MiB. Rotated JPEG needs a second one. With a 64 MiB encoded source that is already about 445 MiB, before runtime, document, progressive-JPEG coefficients, undo, compositing or export.
- With today's base64 string path the 64 MiB file is 85 MiB of text and exists several times over (staged pages, joined string, command, command wire).
- The typed command is encoded under one capacity grant; raster's is 64 MiB, so a command carrying more cannot pass at all.
- Every later pixel operation would refuse a layer above 16 MP.
- Real support needs tiled (or content-addressed) raster pixel storage and a binary ingress that bypasses the typed command. An alternative product decision is to downscale on import. Neither was done.

## Changed

- `🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs`: `ImportStaging::admit_args(args, maximum_bytes)`; new refusal `Size` (`file-import.size`, names the bytes); cumulative byte bound per run.
- Kernel notices (`🏷️notice-labels/🟦️.ts`, `📜️history/🦀️.rs` length 118 to 119, fixture): `file-import.size` EN/DE.
- Plugin traits (`artifact-app-trait`, `artifact-editor-trait`, `editor-app`): `import_maximum_bytes(action)`, default 4 MiB; `🚦️actions/🦀️.rs` passes it at both staging calls.
- Raster `🖥️app`: `importPngFile` declares `commands::import_png::MAX_PAYLOAD_BYTES`.
- Raster `🪜️base64`: pixel and encoded limits use `MAX_IMAGE_PIXELS` / `MAXIMUM_ENCODED_BYTES`; the three decoders' pixel refusals become one EN | DE notice with the number; new `🧪️pixel-limit/` fixture and TS test.
- React shell: size notice names the limit (`byteLimitTextV1`); base64 encoding of a picked file yields and honours cancel; ASCII chunking no longer walks character by character.
- wgpu shell: `FileOpenRefusal.maximum_bytes`, `import_transfer_notice(notice, file, maximum_bytes, locale)`, host-io sends `maximumBytes`; tests updated; shared fixture `🧑‍🎨engine/🧪️tests/🧫️fixtures/📏️import-size-limit/`.

## Not done

- Binary chunks. The interface allows them (`DslValue::Bytes`, pack bytes), but they need a `Vec<u8>` command payload (`🎮️commands`), a bytes read mode in both shells and staging support. Sent alone, any part would be dead code.
- Visible progress and cancel are the existing transfer task; a cancelled pick still holds its partial staged run until a later pick evicts it.
- Resumable BMP/TIFF decoders: only `decode_bmp`/`decode_bmp_controlled` and `decode_tiff_controlled` exist (one call each, no resumable state). Making them resumable is a decoder rewrite; not started.
- No new document-level test for failed or cancelled import; staging emits nothing until a run is whole. Undo stays covered by `raster_file_picker_imports_png_as_one_undoable_layer`.

## Needed from other owners

`🎮️commands/📥️import-png/🦀️.rs`:

- `MAX_FILE_BYTES = 16 * 1024 * 1024` (recommended, untested). Staging and the shells follow automatically. Estimated peak at 16 MiB and 16 MP with rotation: about 250 MiB; two abandoned picks hold up to 43 MiB. 32 MiB would be about 370 MiB and is not recommended. Check tests that assume the old value.
- `raster.import.png-file` in `📄️file` is English only.

`🔌️app-assembly`, `📋️clipboard`: no change needed (paste gets the new pixel notice through `PngIngress`).

## Users of the staged import path

All keep the 4 MiB default, so behaviour is unchanged except that a run above it is now `file-import.size` instead of `file-import.envelope`: space (space pack, media, `.os`), hub remodel, lowpoly, stdio PDF (image, page), shooting, architect, draw (image, SVG), gis, puzzle 2d/3d/5d, procedural generation3d, process3d, remodel frames. Pickers that send `originalMedia` (CAD, norm, layout, draw bounded commands) do not use this staging. Checked by search, not run.

Found, not fixed: stdio PDF page authoring offers 16 MiB (`MAX_SOURCE_BYTES`) while staging stops at 4 MiB of base64. Its owner can declare `import_maximum_bytes` now.

## Tests

Bun 1.4.2: picked-files, picked-file-opening, file-open-import, framework-notices: 65 pass. Raster pixel-limit: 2 pass. No Rust was compiled or run; no TypeScript type check was run.

## Coordinator

Compile and test: kernel media-jobs and kernel (`file-open-import`, `framework-notices`), plugin crate (trait and actions), raster editor and `raster-import-ingress` (`pixel_limit_tests`), wgpu shell crates (`📤️wgpu-file-open-import`, time-travel import notice), TS type check of the React renderer.
