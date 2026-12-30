# JPEG Original passthrough for PDF print export

The [live ordinary PDF route](./pdf-jpeg-original.md) implements the single-raster slice of this audit.

The independent A4 proof embedded each eligible 2481 × 3508 JPEG verbatim as a PDF image XObject. PDF.js recovered the authored physical transform and matched Sharp’s decoded colors for baseline JFIF YCbCr at 4:2:0 and 4:4:4 and for eight-bit grayscale. The 4:2:0 and grayscale controls cover the full A4 sheet. The inset 4:4:4 control checks neutral placement and white margins. An incorrect ColorTransform failed the YCbCr paint comparison. All three original byte ranges matched exactly. The PDFs were 63,064, 113,827 and 38,941 bytes. The library-generated controls cover orientation 6, ICC, progressive JPEG and CMYK. An Adobe-tagged ambiguous sample exercises the marker boundary.

A source with a valid SOI, SOF, tables, scan header and final EOI can still have no entropy body. Sharp reads its dimensions and then refuses the entropy decode. This case rules out accepting a marker-only scan as proof of intact media. Repo run `20261227T154327434Z-36495-odmaou`.

## Live boundary

Ordinary JPEG PDF export uses the retained Original reader, the framework’s paged JPEG decoder, the resident placement cap and the RGB/alpha plane writer. The current workflow can discard source samples when it reduces a large placed photo. Describing that resident raster in a DCT stream would either re-encode or require taking custody of the Original early. The current JPEG decoder reaches entropy and EOI through a fully allocated coefficient plane and sample plane for every component. It follows EOI with IDCT and RGBA reconstruction. A 300 dpi 4:4:4 A4 Original asks for roughly 158 MiB of those arrays and RGBA before reduction. Validating by running that decoder first would preserve the expensive large allocations.

The Place Image metadata cursor in `🎞️reserved-import-job/🖼️jpeg-metadata.rs` returns the encoded width and height at SOF. The shared JPEG decoder already handled valid component and quantization selectors, tables, sampling, restart sequence, bounded reads and terminal EOI. The [bounded JPEG verifier](./jpeg-baseline-verification.md) now implements the entropy-only ownership mode described below. Adding copying or re-encoding in the PDF writer would leave the central issue unresolved.

## Bounded implementation

1. Add a dedicated baseline verification mode in the framework JPEG owner under `🔲️pixels/📸️jpeg/📥️decode`. Reuse `JpegDecodeJob::marker_step`, `frame`, `start_scan`, `scan_validation_step`, the existing 32-byte funded source window and the entropy cursor. Limit the direct path to eight-bit SOF0, one complete ordered scan, one Gray channel or an unambiguous JFIF YCbCr [1, 2, 3] frame, supported sampling and explicit terminal EOI. Use checked DC predictors, consume each AC symbol and amplitude, and require all MCUs and restart markers before accepting EOI. The baseline sequential branch can discard each coefficient immediately. Skip frame-sized allocation, reconstruction and RGBA only in this mode. Keep the existing source, segment and sample limits and independently charge the real work.
2. Return bounded metadata only after complete validation. Distinguish an ineligible but otherwise ordinary media policy from invalid/truncated input and cancellation. APP1/EXIF, APP2/ICC, APP14/Adobe, non-JFIF color interpretation, unsupported sampling/process, multi-scan and four-component input stay on the ordinary path. Detect conflicting metadata throughout the admitted stream. A supported media policy refusal returns the same still-authorized pages to the ordinary decoder after the probe retires. Parse/entropy corruption refuses the export and cannot authorize preview substitution.
3. In Layout `🖼️original-image/🦀️.rs`, branch at `admit_original_paged_raster` for PDF and the exact ordinary placement. Bind the verification result to the same operation/generation, qualified link and Store-verified Original. Use the existing deferred PDF replay seam in `🖼️original-image/pdf-replay.rs` to hold only JPEG dimensions, color and encoded length for committed resources. Reopen through the retained tool and stream the same Original byte spans under the output grant at `PdfSection::ImageBegin` and `ImageRgb`. Keep output provisional, make disappearance/refusal before replay fatal, and retire all source custody before asking for a second resource or sealing the export.
4. In `📕️pdf-png-and-package-encoding/🦀️.rs`, use one image XObject with eight bits, the validated device color space, DCTDecode and exact encoded length. The proven YCbCr path uses ColorTransform 1. Gray has no color transform. The opaque path omits SMask. The current object numbering reserves two IDs per image via `7 + 3 * page_count + 2 * resource` and relies on append-only item offsets. Populate the reserved neighbor with one numbered null object to preserve those offsets and Unicode/form IDs. Reuse the established image matrix and sheet clipping without changing PDF trim or bleed. Keep PDF/PNG/SVG behavior for unrelated media.

The first implementation should admit only a ready local ordinary unrotated PNG-style full-sheet geometry carrying a canonical JPEG, with one validated resource at a time. Color-managed JPEG, oriented JPEG and placed-image cards need additional geometry and color acceptance before using the bypass. The oracle fixtures measure the emitted stream and placement. They do not implement or replace the funded validator.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
repo tools exec --light --language=en node -- "$TICKET/jpeg-dct-print-oracle.mjs" \
  "$TICKET/jpeg-dct-print.json" "$TICKET/🗑️generated/jpeg-dct-print"
```

A mounted test should run two distinct canonical Original placements sequentially, compare the emitted object bytes to the actual verified JPEG inputs, and assert one charged source and terminal retirement before the next reader opens. Use the independent color and physical placement probes for the emitted Layout PDF. Retain the injected late media corruption and cancellation witnesses and verify they never publish a PDF. No mounted Layout product was built for this audit.
