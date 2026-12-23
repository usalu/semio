# Large exports (2026-12-22)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. `P` = `🧰️framework/🔨️modules/🔲️pixels`.

Nothing in Rust was compiled or run (both rounds). No speed was measured, and no 8000x6000 document has been exported yet: the timed test below is what shows it.

## Confirmed in source before changing

- Real: `advance_stack_turn` called `RasterStackJob::advance(1, ..)` in a loop, so export, flatten and merge-down advanced one unit per call.
- Real, narrower than reported: the 32 MiB capacity (`STACK_STOCK`) limited only the blocking path (`raster_composite_image`: serialisers and the `image:out` media). The app's export job runs under the raster turn policy (64 MiB).
- Further export limits: canvas capped at 16,777,216 pixels, a stored (uncompressed) PNG capped at 64 MiB, and the 32 MiB segmented-download cap on base64 text (about 24 MiB of PNG, about 6 megapixels when stored).

## Changes

- `P/🧩️compositing/🦀️.rs`: banded mode (`new_banded`, `band`, `next_band`, `validate_canvas`, `MAX_CANVAS_PIXELS` 64 Mi). One 256-row tile row is held; tile order and arithmetic are unchanged. The advance loop now also yields after an allocation.
- `P/🧩️compositing/🔲️tiles/🦀️.rs`: `band` counts as a tiling phase.
- `P/🧩️compositing/🗂️layers/🦀️.rs`: `banded`, `band_ready`, `band`, `next_band`; planning stops at an allocation.
- `P/📷️png/✍️encode/🧵️rows/` (new): `PngRowEncoder`, rows in, one IDAT per 4096 filtered bytes. `P/🗜️deflate/🦀️.rs`: `push_compact` stores a block the fixed code would expand. Exported through `png_encoding`.
- `X/🚪️io/🧩️composite-and-media/`: each call takes the whole remaining budget, so the span path is used; blocking stock raised to 1 GiB; `RasterCompositeWork::banded`.
- `X/✏️editor/📤️export/`: composite band, encode, base64 page. No whole raw image or whole PNG is held. Work units per turn 4096 (was 1024). Over the download cap the export now refuses with `raster.export.too-large`.
- `X/🧬️schema/📢️fault-notices/🦀️.rs`: EN and DE notice for that code.
- Flatten and merge-down: this task changed no source (only `maximumCompositeUnits` in the bake policy fixture); they use `RasterCompositeWork` and get the span path. Their turns are still bounded by their own 1024 work units.
- Pre-existing compile error fixed in `P/🧩️compositing/🗂️layers/🧪️tests/🦀️.rs` and `.../🎟️work/🧪️tests/🦀️.rs` (`RasterLease` passed where `RasterSourceLease` is required).

Exported pixels are unchanged by construction; the PNG file bytes differ (compressed, several IDAT chunks).

## Memory during export

For a `W` x `H` canvas: one copy of each unique visible source image (4 bytes per source pixel, each at most 64 MiB, in addition to the document); mask coverage at most 64 MiB; one band `W * 256 * 4` (8.2 MB at width 8000, at most 16 MiB); row buffers 8 KiB per group depth; 7.8 KiB pending PNG; one 4 KiB page; finished base64 output at most 32 MiB. The full canvas is never held. The source copies dominate: the timed test's 20 layers of 1600x1500 copy 192 MB.

## Limits that remain

- The PNG must be at most about 24 MiB. Flat and gradient documents at 8000x6000 are expected to fit; photographic ones will be refused. Images that exported before still fit, except incompressible ones within about 0.5 % of the old limit (per-chunk overhead).
- Raising it is a framework contract decision: `ARTIFACT_SEGMENTED_DOWNLOAD_TOTAL_BYTES` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs`), `SEGMENTED_DOWNLOAD_MAXIMUM_TOTAL_BYTES` (`🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🦀️.rs`), and in the sibling `🟦️.ts` `maximumTotalBytes` and `maximumOutstandingChunks` (8192 chunks of 4 KiB), plus its fixture.
- One layer image is still at most 16,777,216 pixels. Flatten and merge-down results are layer images, so they keep that limit; an 8000x6000 flatten is refused with an untranslated internal notice.
- The serialisers and the `image:out` composite media keep the 16 Mi pixel limit and the stored PNG.
- No TypeScript counterpart of the banded compositor or the row encoder.

## Second round: JPEG command

`exportJpeg` ("Export JPEG" / "JPEG exportieren", wire `export-jpeg`) is offered like `exportPng`, with optional `quality` (1 to 100, default 90) and `background` (`#rrggbb`, default white). Same job, contract, banding, progress (`encode-jpeg`: "Encoding JPEG" / "JPEG wird kodiert") and cancellation; downloads `image.jpg`.

- `P/📸️jpeg/✍️encode/` (new, mounted as `semio_framework_pixels::jpeg_encoding`): baseline JFIF, 4:4:4, standard tables, sixteen 8x8 units per call read straight from the band, no line buffer, at most 24,576 bytes per call. The export work now reserves about 28 KB of pending bytes for both formats (was 7.8 KB).
- `X/✏️editor/🎮️commands/📤️export-jpeg/` (new, part of commands-2), row in the command enum, action bridge, `RasterDownloadJobFactory` (now two keys, `RASTER_DOWNLOAD_TOOL_IDS`), proofs, app assembly.
- New notices `raster.export.quality-invalid`, `raster.export.background-invalid`; `too-large` no longer says PNG.
- A JPEG has no alpha: every pixel is composited over the background.
- The command tables, proof count (47), command count (48) and publication-authority fixture are updated. `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` lists commands and needs regenerating (run describe).

GIF, BMP and TIFF are not offered. BMP and uncompressed TIFF would be small to band but hit the 32 MiB download cap from about 6 to 8 megapixels; GIF needs palette quantisation and LZW. The serialisers under `X/🚪️io/📤️export/🧵️serializers/` are registered composers, encode in one blocking call and have no user route.

## Download size: not met, design only

Exports are still refused above 32 MiB of base64 text (about 24 MiB of file). Nothing about the download path changed.

Why it is more than a constant:

1. The guest produces and seals the whole output before it publishes the download; the host drains afterwards. Emitting while producing needs `take-segmented-download-chunk` (`🔌️plugin/🧬️schema/📜️jobs.wit`, `option<list<u8>>`, where `none` means end) to distinguish "not yet" from "end", and the job to publish its handle when it starts instead of on completion.
2. 32 MiB is one shared number: it is the output budget of other plugins' tool contracts and the bound in the media lifecycle, agent artifact route, MCP and both shells' drains. A larger limit must be a second, separate class.
3. Neither shell shows progress for the drain or lets the person cancel it. React aborts `segmentedDownloadAbortRef` only on unmount, wgpu only on `bootAbort`. At 4 KiB per round trip, 256 MiB is 65,536 turns, so both are required.

Design:

- Contract: add `maximumStreamedBytes` = 268,435,456 and `streamedWindowChunks` = 1024 (4 MiB) beside the existing fields (schema, fixture, Rust and TS mirrors). Existing producers keep `maximumTotalBytes`.
- WIT: the take result becomes `variant { chunk(list<u8>), pending, end }`.
- Guest: a streamed download publishes its handle first; `ArtifactOutputChunks` is already a ring (`ArtifactOutputPages`), so size it to the window and have the job yield while it is full. The members registry keeps the entry while unsealed. A host cancel cancels the job; a job fault ends the drain with a fault.
- Encoding `identity` (the drain already reads it), removing the base64 third.
- Drain (`📤️SegmentedDownload/🟦️.ts`, used by React and wgpu): wait on `pending`, bound by bytes and not by 8192 chunks, report bytes through a callback, keep aborting the sink on cancel so nothing is saved.
- Shells: a progress row with Cancel (EN and DE) wired to that signal; the wgpu door (`🚪️host-io/📤️segmented-download`) takes the streamed cap.
- Memory: the guest then holds at most the window; the page holds the Blob parts, at most 256 MiB.

A smaller first step, with no interface change, is `identity` encoding for the raster download alone: the limit would become 32 MiB of file. It was not done.

## Tests

Run and passing (Bun): `P/🧩️compositing/🗂️layers/🧪️tests/🟦️.ts` 13/13 (includes the new band scene against sharp); export TS 13 pass, 2 skip; raster fault notices 7/7; row encoder TS 1 pass, 1 skip. The skipped tests need files written by the Rust tests.

For the coordinator:

1. `repo cargo test -p semio-framework-pixels-compositing-tests` (new `raster_stack_bands_equal_the_whole_canvas_bytes`).
2. `repo cargo test -p semio-framework-pixels-png` (`banded_rows_round_trip_within_the_append_bound`), with `PNG_ROWS_ORACLE_OUTPUT=<dir>`, then `bun test "./P/📷️png/✍️encode/🧵️rows/🧪️tests/🟦️.ts"` with the same variable.
3. Raster io tests (`blocking_composite_admits_a_canvas_above_32_mib`), raster editor tests (export, flatten, merge-down) with `RASTER_EXPORT_ODD_ORACLE_OUTPUT=<file>`, then the export TS test with the same variable.
4. Timed, release build, `--ignored --nocapture export_large_canvas_of_twenty_layers_timed`, with `RASTER_EXPORT_LARGE_ORACLE_OUTPUT=<file>`, then the export TS test with the same variable.
5. Also check the surface paint crate (it drives `CompositeJob`) and re-run describe for the new notice code.

Second round, run with Bun: export TS 15 pass, 3 skip; `P/📸️jpeg/✍️encode/🧪️tests/🟦️.ts` 1 pass, 1 skip. A throwaway TypeScript transliteration of the Rust encoder, reading its tables from the Rust source, decoded in sharp with mean errors 1.19, 1.02, 0.00, 1.10 against 1.16, 0.95, 0.00, 1.04 for sharp's own encoder. That checks the tables and the format, not the compiled Rust.

Raster fault notices now 6 pass, 1 fail: `raster-layer-group-required`, `raster-layer-selection-required` (`arrange-layers`), `raster.merge-needs-two`, `raster.merge-not-adjacent` (`🖱️selection`) have no notice. They are not from this work.

Coordinator, in addition:

6. Compile `semio-framework-pixels`, raster editor commands-2, editor commands and raster editor.
7. `repo cargo test -p semio-framework-pixels banded_jpeg` with `JPEG_ROWS_ORACLE_OUTPUT=<dir>`, then `bun test "./P/📸️jpeg/✍️encode/🧪️tests/🟦️.ts"` with the same variable.
8. Raster editor tests (`export_jpeg_*`, the wire and action bridge laws) with `RASTER_EXPORT_JPEG_ORACLE_OUTPUT=<file>`, then the export TS test with the same variable.

`jpeg_command_download_publishes_one_jpeg_and_preserves_the_document` drives the command through the mounted app to its receipt. Not covered: there is no timed large JPEG test, and JPEG cancellation relies on the shared job (no JPEG-specific cancel test).
