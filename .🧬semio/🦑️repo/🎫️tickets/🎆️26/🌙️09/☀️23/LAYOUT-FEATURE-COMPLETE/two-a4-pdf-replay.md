# Sequential Original replay for multi-page PDF

A multi-page PDF whose planned raster placements are eligible ordinary full-sheet PNG images can preserve each Original at its full sample extent. The plan checks local linked metadata, exact forward placement, source dimensions, and the existing per-image caps. A known mixed raster plan continues through the existing first-stream and resident fallback routes. The change leaves placed cards and PNG archives on their existing multi-page paths.

## Mounted ownership and PDF ordering

1. The existing mounted Original reader opens the Store-qualified link under the initiating operation and verifies its digest. For an eligible PNG with the expected noninterlaced header, the PDF planner records the full-size streamed raster descriptor and returns the input donor unchanged to the retained reader for closure. There is no live stream slot or resident copy for that verified placement.
2. PDF catalog, page and content objects still follow the existing object numbering and xref order. The ordinary placement matrix is fixed by the plan. At the marked `ImageBegin`, the retained tool opens a fresh session for the same immutable snapshot link and Store digest. The read is verified again before the one available PDF row owner can take those exact pages.
3. The writer emits RGB, retires the first decoder, replays the same admitted pages for the soft mask and checks terminal Adler. At `ImageAlphaEnd` it takes a funded turn to clear the retired resource slot before moving on. The next credentialed read cannot start while that stream slot is occupied. No resident RGB or soft-mask planes are kept for these streamed placements.
4. Initial missing or unavailable media, an unqualified or visibly mixed raster plan, and a source header mismatch use the existing admission and fallback policies. A previously verified Original becoming unavailable or corrupt on resource replay refuses the provisional export. The retained tool still returns only the sealed output queue. Cancellation closes the active reader or writer owner through the existing retirement path.

The read session is scoped by operation, generation, document, revision, link address and digest. Each fresh session creates a new Open round with an alias to the same mounted host and wake. Both visits incur a bounded read and digest pass. The existing output rope holds emitted PDF bytes separately from Original custody. An exceptional format or metadata disagreement confirmed by the reader can still enter the ordinary resident fallback path for that placement.

The PDF writer accesses only the crate-visible stream item index and chunk/plane methods. The isolated harness mounts the replay and stream under an `original_image` module and compiles calls from a sibling writer, matching production visibility.

## Verification

- The isolated live replay and PDF stream owners processed two distinct neutral sources under one original caller. The test checked denied grants at descriptor admission and final slot release, exact preflight donor retention, changed-header refusal without taking the donor, the two verification reads followed by two replay reads, both resource planes, and terminal retirement before the next request. Repo run `20261227T151650598Z-6054-qbnuv5`.
- The same replay owner streamed both distinct 2481 × 3508 A4 fixtures and wrote the two RGB/soft-mask pairs incrementally. The independent PDF.js witness accepted both full-size resources and verified each page's distinct opaque and translucent paint. Repo runs `20261227T152126892Z-24010-6lvbt1` and `20261227T151948899Z-18341-6th5l8`.
- Nine changed Rust production and mounted-test files parsed. The mounted fixture contains ordinary two-page PDF, a mixed rotated PDF, the unchanged placed-card PDF, and PNG archive controls. Its ordinary PDF checks full resource dimensions and exact read order `[0, 1, 0, 1]`. The mixed and card PDF controls check one stream plus one resident resource. The ZIP controls still check resident allocations and independent output density. Mounted execution awaits a native Layout slot. Repo run `20261227T151948834Z-18342-ssu83a`.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/two-a4-originals"
FIXTURE="$TICKET/two-a4-originals.json"

repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --prepare
repo tools exec --light --language=en python3 -- "$TICKET/pdf-row-owner-probe.py" \
  "$EDITOR" "$TICKET" "$TICKET/pdf-row-owner-probe.rs" "$OUT" --pdf-replay-dispatch
repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --sequential-pdf

SEMIO_TWO_A4_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::two_a4::two_a4_exports_expose_the_current_pdf_and_png_row_stream_boundary -- --exact --ignored
repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --mounted
```
