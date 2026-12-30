# Two-page A4 Original export and bounded ownership

This audit records the initial planner behavior. The live sequential ordinary routes supersede the direct-image rows for [PDF](./two-a4-pdf-replay.md) and [PNG ZIP](./two-a4-png-replay.md). The placed-card observations still apply.

The neutral fixture uses two different 2481 × 3508 RGBA PNG Originals on exact A4 pages at 300 dpi. Each source has opaque paint, a distinct translucent band, and a second opaque band. Both direct image frames and ordinary image cards use the default forward full-sheet geometry. The audit distinguishes source samples from the PNG file's output samples.

| Live selection | Page 1 source samples | Page 2 source samples | Output treatment |
| --- | ---: | ---: | --- |
| Two-page PDF | 2481 × 3508 | 1722 × 2435 | First raster can stream RGB and soft mask. The second uses its resident allowance. |
| Two-page PNG ZIP | 1217 × 1721 | 1217 × 1721 | Both resident placements share the 4,194,304-sample cap. Each output PNG still encodes at 2481 × 3508 with pHYs 11,811. |
| Two separately selected PDF or PNG pages | 2481 × 3508 | 2481 × 3508 | Each independent job can own one eligible Original stream. |

These are planner results for the stated fixture. The staged mounted test checks the actual internal source extents for both frame kinds. Independent PDF.js and Sharp decoded the Skia/Sharp reference artifact matrix and confirmed that output PNG dimensions and density alone do not measure held source quality. Repo run `20261227T144406718Z-55091-03t2dq`.

## Current ownership boundary

- `placed_card_candidate` rejects any later raster once the plan or first stream holds a placement. `pdf_png_target` rejects any image after Fidelity has an image resource or PDF stream owner. `prepare_pdf_png` removes only the admitted stream placement from the resident allowance. `PdfSection::ImageAlphaEnd` advances the PDF resource cursor after the two passes, but the planner had already resolved all Originals during its global fidelity pass. Clearing the first stream field at emission would leave the later placements already resolved to resident images.
- `forward_png_target` and the placed-card PNG candidate explicitly refuse bundled pages. During `encode_one`, global Fidelity currently requests and prepares the planned images before archive emission starts. `encode_archive_one` opens one ZIP member and calls `open_page`; the row gate then checks the page output cursor. `finish_page` records the member and advances the archive page, which is the appropriate sequential boundary.
- The ordinary fallback can briefly retain the encoded Original and a resident decoded raster during reduction. The shared thread-local `CardHost` can also retain an exact `CardFinished` after the export drops its borrower. Its eviction is capacity/pass-driven, with current-pass slots protected. A strict page-local fallback therefore needs an export-owned exact card session or an explicitly retired noncached result while leaving the preview cache available. End all per-page export owners before moving to the next source. The emitted output rope and PDF/ZIP directory metadata can accumulate under their separate limits.

## Sequential integration

1. Preserve page, ordered plan item, qualified link address, neutral geometry and expected sample extent as a deferred placement. Building the global plan must not open the media or retain its bytes. Bind each subsequent read to the exact operation, generation and selected page/item until its terminal custody returns.
2. Start the PNG ticket at the selected archive member before its first Fill turn. Admit a single verified Original and complete the existing eXIf witness under its funded decoder. Use the existing row window and finish gate. On eXIf, unsupported media or an allowed preview fallback, resolve and paint that member with the existing card/ordinary policy. Wait for the reader, decoder, window, any fallback raster, and partial replacement to retire before recording the member and opening the next one.
3. For PDF, schedule a resource phase for the next eligible page before the corresponding page content is finalized. The phase owns one verified Original, emits color and mask under the existing replay contract, and retires before the next credentialed read. Retain the completed geometry, resource ID, loss and offsets for later content. PDF objects can be written in resource order and referenced from their pages. The existing Layout writer's global resources and page content are coupled. The append-only `pdf_object_offset` requires `id == len + 1`. Allocate page object IDs in the sequential resource-first order to reuse that offset owner, or fund indexed offsets if preserving the current IDs. The independent stream proof uses consecutive IDs, writes the resources immediately before their page content, and checks PDF.js interoperability. It must settle orientation-aware fallback or a placeholder before that page's paint operation is written. A deferred XObject added after already-written content would lock in the wrong clip or matrix on fallback.
4. Cancel and corruption must stop before any next-page read. Nothing publishes until the existing PDF xref/trailer or ZIP central directory is complete. Keep pending file data provisional and close active inputs in reverse dependency order. A successful intermediate page allows the next read only after retirement, without increasing the current pixel, source-byte, or output limits.

The isolated `PrintSheetSequence` consumes one immutable generated source at a time through the live PNG/PDF owners. Each callback returns after codec completion and controlled retirement. Both formats rendered two distinct full-resolution A4 sources sequentially. PDF.js accepted both 2481 × 3508 color/soft-mask objects in the resource-first reference PDF. fflate and Sharp accepted both independently validated 2481 × 3508 PNG members with 11,811 pixels per metre, distinct color and alpha, and CRCs through IEND. Repo runs `20261227T144633562Z-63099-odad4v`, `20261227T144633505Z-63097-iwoq64` and `20261227T144949554Z-74526-91igxk`. The file-backed fixture exercises codec and owner composition. Mounted read authority and production dispatch remain pending. The sealed package was outside this work.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/two-a4-originals"
FIXTURE="$TICKET/two-a4-originals.json"

repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --reference

SEMIO_TWO_A4_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::two_a4::two_a4_exports_expose_the_current_pdf_and_png_row_stream_boundary -- --exact --ignored

repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --mounted

repo tools exec --light --language=en python3 -- "$TICKET/pdf-row-owner-probe.py" \
  "$EDITOR" "$TICKET" "$TICKET/pdf-row-owner-probe.rs" "$OUT" --sequential-pdf
repo tools exec --light --language=en python3 -- "$TICKET/pdf-row-owner-probe.py" \
  "$EDITOR" "$TICKET" "$TICKET/pdf-row-owner-probe.rs" "$OUT" --sequential-png
repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --sequential
```

The mounted suite remains pending a native Layout slot. The live test module parses and the isolated harness compiles. Repo runs `20261227T144626054Z-62574-bwn3ij` and `20261227T144549380Z-60573-4d13nj`.
