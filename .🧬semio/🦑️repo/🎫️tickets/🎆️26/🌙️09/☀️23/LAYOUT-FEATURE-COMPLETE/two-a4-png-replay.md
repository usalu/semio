# Full-resolution PNG archive replay

Multi-page PNG export now retains full source resolution for ordinary axis-aligned images filling selected pages exactly. The high-resolution route opens one verified PNG Original at a time. Each page can contain one eligible raster placement alongside vector objects. The existing raster, compressed-source and download limits still apply. The selected raster extent must agree with the ready local link metadata and the verified PNG header. Known mixed placements, multiple images on one page, and placed image cards use the existing resident route.

During Fidelity preparation, the retained export tool verifies the qualified Original and the job records a dimensions-only marker. The source reader and its pages retire before the next initial request. The first Fill turn reaching that marker inside the matching open ZIP member reopens the same source through the operation’s existing authority. The four-row sample window feeds the PNG encoder. After the last pixels are painted, the codec validates the remaining source and pays for the source, window and owner retirement. Only then can the encoder write IEND and finish the ZIP member. The original ZIP writer records the exact CRC and byte range for each PNG, then replays those records into the central directory.

A confirmed absent Original during initial preparation follows the existing preview policy. Refusal, corruption or disappearance after an exact source has been selected prevents the provisional archive from publishing. The normal cancellation path retires the active source and output. The isolated test also covers preflight and replay funding refusal, invalid second source headers, matching-page scope, and denial of the terminal slot-detach turn.

## Verification

- Two small independent PNG fixtures passed through the exact replay selector, forward decoder, row encoder and ZIP page framing in the cached native lane. The fixture file-backed output seam implements the same member CRC contract as the output rope. Both readers and row owners settled in source order `[0, 1, 0, 1]`. Python’s ZIP reader independently verified exact ASCII/UTF-8 flags and matching local descriptors and central CRCs. Repo runs `20261227T153703693Z-11423-m9kfg1` and `20261227T153725135Z-12258-2rbvrq`.
- The same focused native harness passed the neighboring deferred PDF route after the shared admission changes. Repo run `20261227T153725623Z-12260-0dvnym`.
- The native replay processed both 2481 × 3508 A4 Originals in order `[0, 1, 0, 1]` and retired each source before IEND. fflate, Node’s CRC and Sharp confirmed two ordered stored PNG members, matching local and central names, descriptor CRCs and sizes, all PNG chunk CRCs, 11,811 pixels per metre, and distinct opaque and alpha-composited colors. Repo runs `20261227T153436973Z-1995-am4zeb` and `20261227T153834306Z-16280-oztaha`.
- The mounted Layout export test remains queued for a native slot. Its ordinary assertions check all four Original requests in order, two full source extents, and terminal owners. Its card and mixed assertions check the prior resident bounds. All 12 revised Rust production and acceptance modules parsed under the pinned compiler. Repo run `20261227T153828175Z-15718-m8art2`.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/two-a4-originals"
FIXTURE="$TICKET/two-a4-originals.json"

repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --prepare
repo tools exec --light --language=en python3 -- "$TICKET/pdf-row-owner-probe.py" \
  "$EDITOR" "$TICKET" "$TICKET/pdf-row-owner-probe.rs" "$OUT" --png-archive-replay
repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --archive-replay

SEMIO_TWO_A4_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::two_a4::two_a4_exports_expose_the_current_pdf_and_png_row_stream_boundary -- --exact --ignored
repo tools exec --light --language=en node -- "$TICKET/two-a4-originals-oracle.mjs" "$FIXTURE" "$OUT" --mounted
```
