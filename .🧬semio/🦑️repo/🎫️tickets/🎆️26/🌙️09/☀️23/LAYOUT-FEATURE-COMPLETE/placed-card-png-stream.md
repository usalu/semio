# Full-sheet placed PNG cards in PNG export

The live retained PNG exporter now uses the same Original verification and funded eXIf chunk walk as the placed-card PDF exporter. An eligible card fills the single selected trim page, has neutral forward full-window geometry from `plain_print_rect`, comes from a ready qualified local PNG, and is the first planned raster resource. The actual noninterlaced source samples must exactly match the page and contained image at the requested scale above the resident image budget.

The image rectangle and rectangular clip stay in the authored Layout coordinates. The shared sampler maps taps to the actual contained image, applies the clip at each sample, and leaves the fractional letterbox on paper. The four-row window follows the monotone source apron, and painter ordering and pHYs remain the existing PNG writer's. The encoder waits before final IEND until the source verifies its terminal Adler and the decoder and window are retired.

Valid eXIf or a damaged chunk walk returns the exact verified encoded pages to the ordinary card route. The reader remains active while the witness owns the pages, and the witness and unused window retire before the normal card decoder takes over. The existing diagnostic policy for a missing Original or address digest mismatch remains intact. Rotations, non-neutral geometry, non-PNGs, source-dimension mismatch and multi-page requests use their existing paths. The sealed build was outside this change.

## Verification

- Four native sampler tests passed, including the default A4 contain offset, fractional letterbox and monotone row apron within four rows. Repo run `20261227T143541943Z-25404-ank07a`.
- The isolated live PNG witness, row owner and encoder passed a neutral 6 × 5 card, denied grants, terminal Adler refusal, cancelled retirement, and exact page addresses and byte body for early eXIf, late eXIf and damaged chunk fallback. Sharp independently verified all 30 pixels, including letterbox and fractional trim, transparency, 300 dpi density and CRCs through IEND. Repo runs `20261227T143903754Z-35439-s9b0yp` and `20261227T143929237Z-37806-hl45em`.
- The full isolated A4 encode completed all 3,508 paid rows at 2,481 pixels each. The independent Sharp oracle confirmed 49 samples, the sub-point contain letterbox and physical edges, opacity, pHYs=11,811 and CRC through IEND. Repo runs `20261227T143929416Z-37807-ppb8gf` and `20261227T144058137Z-44388-nnziel`.
- The existing PDF row owner still passed first pass, replay, alpha, bad Adler refusal and cancellation after the witness transition was shared. Repo run `20261227T143955129Z-40216-v0co7y`.
- Nine changed Layout Rust files parsed. The mounted exact Layout test is staged for a native slot. The isolated fixture runs the production witness, sampler, PNG row owner and codec with a small stand-in for Layout plan storage and painter scheduling. Repo run `20261227T143919570Z-36889-lffhw0`.

## Mounted proof

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/pdf-row-stream/placed-proof"
FIXTURE="$EDITOR/⚙️engine/📤️export/🖼️original-image/pdf-row-stream.json"

repo tools exec --light --language=en node -- "$TICKET/pdf-row-stream-oracle.mjs" "$FIXTURE" "$OUT"

SEMIO_PDF_ROW_FIXTURE_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::placed_card_png_stream_preserves_contain_clip_and_density -- --exact --ignored

repo tools exec --light --language=en node -- "$TICKET/png-forward-gate-oracle.mjs" \
  "$OUT/full-sheet.png" "$OUT/placed-image-print.png" "$FIXTURE" --placed
```

For the isolated proof, use [the native launcher](./pdf-row-owner-probe.py) with its normal first three arguments and `--png-card`. It defaults to the neutral small fixture. Prepare A4 with `pdf-row-stream-oracle.mjs "$FIXTURE" "$OUT" --prepare-owner` then pass `"$OUT/a4-owner"` before `--png-card`. The output is `placed-gated-output.png` next to `owner-input.png`. Pass both to [the Sharp oracle](./png-forward-gate-oracle.mjs) with the flag `--placed` and add `"$FIXTURE"` for A4.
