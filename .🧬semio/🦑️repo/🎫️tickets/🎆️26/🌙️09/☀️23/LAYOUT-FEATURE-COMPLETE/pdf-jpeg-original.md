# Layout PDF JPEG Original passthrough

Layout now embeds the verified encoded JPEG directly when an ordinary local image fills a selected PDF sheet at the planned print sample extent and is the sole raster placement in the selected document. The gate checks the authored rectangle and link dimensions, then the actual qualified Original and SOF dimensions. The scope allows vector overlays and keeps the existing page and bleed geometry. Image cards, rotated or inset placements, multiple rasters, and unsupported JPEG profiles continue through the existing resident decoder.

The retained tool verifies the qualified Original under its mounted authority before delivery. Delivery advances the first-party baseline entropy verifier in funded turns, then moves the exact paged source into the PDF owner. The verifier’s fixed state retires before delivery completes. An unsupported profile or an otherwise valid SOF mismatch returns the same Original to the ordinary decoder. A corrupted canonical scan or cancelled operation cannot complete the delivery.

The PDF writer emits the JPEG bytes in funded chunks of at most 4,096 bytes. It uses DeviceGray for verified grayscale and DeviceRGB with ColorTransform 1 for verified JFIF YCbCr. Opaque JPEG needs no soft mask. The existing paired resource numbering is preserved through a null object in the unused slot. The Original pages retire before the JPEG stream closes and the PDF can seal.

## Verification

- The isolated native runner compiled the real verifier, Layout JPEG dispatcher, retained source owner, dictionary and byte append seam. Two 2481 × 3508 A4 PDFs used exact encoded Originals. The same run exercised early backpressure, terminal retirement, a progressive fallback that preserved the exact donor address and bytes, invalid canonical entropy, cancellation, and the rotated and multi-raster gates. Repo run `20261227T160232026Z-13568-sb0kz1`.
- PDF.js and Sharp independently checked the emitted object lengths, byte parity, grayscale and YCbCr color, placement, exact A4 media boxes, and the spare resource object. Repo run `20261227T160301823Z-15451-un87g1`.
- The mounted Layout suite exercises the retained Original delivery and the PDF output writer through their engine entry points using both colors, progressive fallback and canonical corrupt entropy. It is staged for the next native Layout slot. All 11 revised Layout source and test modules parsed. Repo run `20261227T160251874Z-14766-whcnln`.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/jpeg-dct-print"
FIXTURE="$TICKET/jpeg-dct-print.json"

repo tools exec --light --language=en node -- "$TICKET/jpeg-dct-print-oracle.mjs" "$FIXTURE" "$OUT"
repo tools exec --light --language=en python3 -- "$TICKET/jpeg-baseline-native.py" "$TICKET" "$OUT" "$EDITOR"
repo tools exec --light --language=en node -- "$TICKET/jpeg-dct-print-oracle.mjs" "$FIXTURE" "$OUT" --isolated

SEMIO_JPEG_DCT_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::pdf_jpeg::pdf_embeds_verified_jpeg_original_and_keeps_fallback -- --exact --ignored
repo tools exec --light --language=en node -- "$TICKET/jpeg-dct-print-oracle.mjs" "$FIXTURE" "$OUT" --mounted
```
