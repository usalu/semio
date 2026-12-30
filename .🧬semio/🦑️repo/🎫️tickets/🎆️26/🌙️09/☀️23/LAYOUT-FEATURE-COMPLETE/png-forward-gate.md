# Full-sheet PNG export row gate

A selected single page can stream its first ordinary full-sheet PNG Original when the exact forward placement and noninterlaced source dimensions match the requested page samples above the resident image budget. The retained mounted read still verifies the Original before the existing PNG decoder takes its pages. The branch preserves the encoded-axis behavior of the ordinary paged PNG decoder. A source header mismatch, rotation, partial-page placement, additional selected pages, unsupported image cards or a different media format uses the existing path. The [neutral full-sheet card route](./placed-card-png-stream.md) now uses the same row gate with the original contain clip.

Before the painter enters each row, the same admitted decoder supplies the complete source apron to a four-row window. The full-sheet image enters normal painter ordering and uses the shared premultiplied sampler and paper coverage. The PNG row encoder keeps its existing pHYs density and PNG chunk output. The last painted row waits until the source verifies its terminal Adler checksum and the decoder and row window have retired. A corrupted or cancelled source cannot send IEND to the output path.

## Verification

- The isolated live forward owner, retained PNG decoder and production row encoder passed the neutral 6 × 5 handoff, denied funding, terminal Adler refusal, cancellation after the first row loan and complete retirement. Repo run `20261227T143024895Z-6251-s7kk4z`.
- The independent Sharp and Node oracle decoded the result and verified all 30 pixels, fractional right/bottom paper coverage, transparency, pHYs at 11,811 pixels per metre and exact CRCs through IEND. Repo run `20261227T143049729Z-8354-8015mh`.
- The full isolated decoder, gate and encoder completed all 3,508 A4 rows at 2,481 pixels each. The independent Sharp oracle accepted 49 sample positions, including physical edges and row transitions, clipping, opacity, density and CRCs through the exact final IEND. Repo runs `20261227T143134313Z-10859-p037zu` and `20261227T143346513Z-20886-4gjwuq`.
- Ten changed Layout Rust files parsed. Repo run `20261227T143134592Z-10860-z4xsx0`.
- A focused mounted test drives the normal PDF/PNG Layout fixture through actual planning, Original admission, paint, encode and close. A native Layout compiler slot is still needed to run it. The isolated native proof exercises the actual forward owner and framework encoder under an equivalent row caller. The sealed build was outside this work.

## Mounted proof

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/pdf-row-stream/placed-proof"
FIXTURE="$EDITOR/⚙️engine/📤️export/🖼️original-image/pdf-row-stream.json"

repo tools exec --light --language=en node -- "$TICKET/pdf-row-stream-oracle.mjs" "$FIXTURE" "$OUT"

SEMIO_PDF_ROW_FIXTURE_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::original_png_stream_hands_every_row_to_the_mounted_encoder -- --exact --ignored

repo tools exec --light --language=en node -- "$TICKET/png-forward-gate-oracle.mjs" \
  "$OUT/full-sheet.png" "$OUT/full-sheet-export.png" "$FIXTURE"
```

The [isolated launcher](./pdf-row-owner-probe.py) takes the normal first three arguments and the option `--png-forward`. It defaults to the small neutral input. For A4, prepare the independent input with `pdf-row-stream-oracle.mjs "$FIXTURE" "$OUT" --prepare-owner` then pass `"$OUT/a4-owner"` before `--png-forward`. The output is `forward-gated-output.png` beside `owner-input.png`. Pass both to [the Sharp oracle](./png-forward-gate-oracle.mjs), plus `"$FIXTURE"` for A4.
