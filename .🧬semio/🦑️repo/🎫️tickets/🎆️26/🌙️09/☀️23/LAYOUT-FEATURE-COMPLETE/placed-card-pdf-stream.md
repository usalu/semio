# Full-sheet placed PNG cards in PDF export

The live retained PDF export asks the existing image card Plan for its neutral forward image and rectangular clip. A ready qualified local PNG can stream when the card fills the trim page, its rendered 300 dpi extent exactly matches the retained IHDR samples above the resident image budget, and it is the first planned raster resource. The real Place Image card keeps its fractional contain offset. The writer emits the image matrix and rectangular clip in trim coordinates within the separate bleed transform.

The mounted Original reader still checks the exact addressed content before offering its pages. The existing PNG chunk walk checks CRCs through the exact IEND boundary under normal limits. The bounded PDF writer resumes that same decoder when eXIf is absent. Its RGB and soft-mask passes use the same encoded pages. Both planes validate the terminal Adler checksum before publication. On eXIf or invalid PNG chunk structure, the candidate returns its unchanged encoded pages and retires its scratch before the existing orientation-aware card decoder takes over. The mounted reader stays active while its donor is temporarily empty. Missing and digest corruption continue through the existing card diagnostics. Unsupported geometry or media stay on the ordinary card path, and cancellation closes the candidate through the existing fidelity retirement stage.

Scope is the first qualifying full-sheet image on PDF. PNG and SVG output, smaller/resampled PDF placements, authored crop, rotations, rounded clips, and non-PNG Originals retain their existing render paths. Neither the frozen build nor the replay was changed.

## Verification

- The isolated live PNG and PDF stream owner fixture passed all color and opacity samples for the small neutral image, exact contained A4 geometry, early and late eXIf fallback with the same backing address, invalid chunk fallback with the same bytes, denied witness work, terminal Adler corruption, cancellation between planes and retirement. Repo run `20261227T142042436Z-75309-kb4k9q`.
- A 2481 × 3508 run passed independent byte equality for all samples on both PDF planes and completed exact source replay and retirement. PDF.js then accepted the owner-plane PDF, including the fractional contain transform and rectangular clip, exact source extent, color, soft mask and white bleed. Repo runs `20261227T142204678Z-81467-1qho8h` and `20261227T142252148Z-83986-1n1kjj`.
- All nine edited Layout Rust files parsed with rustfmt. Repo run `20261227T142153704Z-80936-d2gqqe`.
- The mounted `placed_card_pdf_stream_preserves_contain_and_mask` test is staged for the next native Layout build. The isolated owner harness exercises the exact stream implementation, with a small stand-in for Layout plan storage. It does not certify the mounted dispatcher or the Pages build.

## Mounted proof

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/pdf-row-stream/placed-proof"
FIXTURE="$EDITOR/⚙️engine/📤️export/🖼️original-image/pdf-row-stream.json"

repo tools exec --light --language=en node -- "$TICKET/pdf-row-stream-oracle.mjs" "$FIXTURE" "$OUT"

SEMIO_PDF_ROW_FIXTURE_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::placed_card_pdf_stream_preserves_contain_and_mask -- --exact --ignored

repo tools exec --light --language=en node -- "$TICKET/pdf-row-stream-oracle.mjs" \
  "$FIXTURE" "$OUT" --placed "$OUT/placed-image-print.pdf"
```

[The independent PDF.js oracle](./pdf-row-stream-oracle.mjs) checks the source extent, both raw image planes, rendered samples, alpha, trim, bleed, fractional contain placement and the card clip. To reproduce the isolated owner proof, use `--prepare-owner` then run [the native fixture launcher](./pdf-row-owner-probe.py) with the output `a4-owner` directory as the fourth argument. Verify those written RGB and alpha planes with `--owner-placed "$OUT/a4-owner"`.
