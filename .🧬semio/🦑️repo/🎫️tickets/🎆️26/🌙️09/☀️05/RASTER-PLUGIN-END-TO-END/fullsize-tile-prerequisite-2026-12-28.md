# Full-size tile storage prerequisite, 28 December 2026

The neutral `🌅large.json` fixture specifies a 2,051 × 2,047 image, 4,198,397 pixels, with patches crossing tile boundaries and reaching the bottom-right edge. The test creates the pixel source using Sharp, writes it through the real TypeScript `EncodeJob` and reconstructs it with `ReadJob`. Every RGBA byte matched Sharp. Run `20261228T080242207Z-33122-ewuga8` passed the full 15-test tile suite.

This tests whole-buffer ingestion into the existing tile tree. It does not show bounded streaming import or change the editor's limit. The current row-picture TypeScript suite fails to load because `RowEncodeJob` and `RowPreview` are imported from the tile module but are not exported, and no TypeScript row implementation exists at `🌊️rows/🟦️.ts`. Run `20261228T080104043Z-29174-smyd90` failed before executing tests. The Rust `🌊️rows/🦀️.rs` exists, but the live tile crate root currently does not declare or export it. The row-picture integration and persisted blob lifecycle still need complete Rust and TypeScript implementations, validation and application wiring before raising the editor cap.

## Row encoder activation

The tile module now exports the TypeScript `RowEncodeJob` and `RowPreview` with a bounded 128-row band, all eight orientation mappings, resumable tile filing and alpha-weighted previews. The Rust crate root now declares and exports its existing row implementation. The editor's picture cap remains unchanged.

Run `20261228T080501673Z-38506-pamuxs` passed 14 row tests and 261 assertions. The new large case writes each row of the Sharp image through the job and compares the reconstructed pixels byte-for-byte, including cross-tile and far-edge patches. The prior 13 fixtures cover all eight EXIF orientations, narrow dimensions, previews, content-addressed roots and input refusal.

Run `20261228T080609592Z-41042-8ixvpw` compiled the live Rust tile crate with the real first-party hash and a DEFLATE stub. Its 4,198,397-pixel nonuniform image produced the same root from row and contiguous ingestion. The probe does not exercise DEFLATE and does not replace a full Cargo build. Probe inputs are `fullsize-native-row-probe.rs` and `fullsize-native-row-probe.py`.

The picture suite now loads, and three tests remain failing in `20261228T080433419Z-37317-qf0m30`. Both TypeScript PNG and JPEG decoder jobs lack the `banded`, `band` and `resume` methods assumed by the existing picture wrapper. Progressive JPEG and interlaced PNG passed their whole-image cases. The basic streaming decoder support and application ownership and persistence remain to be implemented before a full-resolution editor import.

## PNG scanline output

The TypeScript PNG decoder supports selecting band mode before decoding. It allocates one RGBA output row, pauses as soon as the row is complete, exposes it until `resume`, and verifies the complete compressed stream and Adler checksum before completion. It rejects interlaced input in band mode, enforces the existing per-turn allocation grants, and makes cancellation sticky while a row is held.

Run `20261228T080904480Z-47988-f2q7b2` passed 83 whole-image and band tests with 866,651 assertions, including Sharp comparisons across RGBA, RGB, palette and 16-bit fixtures, constant allocation across different image heights and cancellation. Run `20261228T080835487Z-46906-ivayiz` streamed the 2,051 × 2,047 PNG through `PictureTilesJob` and reconstructed pixels exactly against Sharp. The picture-suite run `20261228T080817893Z-46335-n3rhsh` passed PNG, interlaced PNG, progressive JPEG and truncation checks, and failed the baseline JPEG case because `JpegDecodeJob.banded` is absent.

The existing whole-image JPEG decoder allocates coefficient and sample storage for all rows before entropy decoding. A bounded baseline JPEG implementation requires MCU-row scheduling and owned output-band state. The earlier `l3-jpeg-rows.patch` contains a separate TypeScript row decoder, but it predates the current grant and cancellation interface and needs integration and differential validation. The separate `jpeg-row-streaming-on-0533.patch` covers Rust changes only. Neither is included in the running build.

## Baseline JPEG MCU bands

The TypeScript JPEG decoder now admits sequential single-scan band mode before decoding. It allocates coefficient and sample storage for one MCU row and an output band, decodes and transforms that row, then pauses with its band borrowed until resume. It retains existing per-step grant accounting and source ownership, rejects progressive and multiple scans in band mode, and preserves whole-image decoding for those formats. The current static editor release has not been changed.

Run `20261228T081347980Z-58237-q0tyok` passed the ordinary JPEG, band and picture-to-tiles suites, 18 tests and 49,840 assertions. The band corpus compares grayscale, 4:2:0 and 4:4:4 at full, half and eighth resolution with the whole decoder and Sharp. Its height test observes equal funded allocations for 64 and 1,024 rows. New checks cover zero item, depth, copy and allocation grants, unchanged held bands, cancellation and a missing final marker. A 2,051 × 2,047 baseline JPEG was decoded by MCU band, filed into tiles and compared with Sharp within the existing per-channel tolerance. The large case took 3.87 seconds in that run.

The changed product file is `🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🟦️.ts`. Tests changed in its `🧪️tests/🎞️bands/🟦️.ts` and in `🧱️tiles/🌊️rows/🖼️picture/🧪️tests/🟦️.ts`. The native JPEG band path and application import, persistence and recovery wiring remain unverified and incomplete. The current R10 Pages cut is unchanged.

## Native PNG status

The live PNG crate already exports `PngScanlineDecoder` and `PngScanlineStep`, re-exported by the codecs and pixels crates. For non-interlaced files it inflates incrementally and yields an RGBA row. `PictureTilesJob` consumes those rows through the native `RowEncodeJob`. A native fixture compares scanlines with the independent `image` crate, but it has not been run in this work.

The native constructor walks chunk headers and pre-IDAT metadata synchronously. Adam7 images take an eager whole-image decode, and the scanline API does not expose the newer retained allocation-grant interface. Thus the presence of the row path does not establish fully funded or entirely nonblocking full-resolution import. No native PNG code was changed.

The native JPEG decoder has no `banded`, `band` or `resume` API. The older `jpeg-row-streaming-on-0533.patch` cleanly matches the current source, but retains full RGBA output and changes the default decode schedule. Its coefficient-memory optimization is not the row-band handoff required by native `PictureTilesJob`.


The native picture-to-tiles module found under `🧱️tiles/🌊️rows/🖼️picture` is source only. The tile crate now mounts the row encoder but has neither a module declaration for the picture adapter nor a codec dependency. The aggregate pixels crate mounts the codecs but does not declare the tile dependency or the adapter. Thus the statements above about how `PictureTilesJob` consumes native PNG rows describe the adapter's source, not a mounted native application route. A narrow integration boundary is the aggregate pixels crate or a picture-adapter crate depending on both codecs and tile storage. The existing native JPEG adapter call needs the separate validated band API before mounting. Keep the low-level tile crate codec-independent.
