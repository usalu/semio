# Full-sheet PNG Originals in PDF export

The live PDF writer can stream the first raster placement when it is an ordinary, unrotated PNG Original covering the entire trim page and its sample dimensions match the 300 dpi placement. Eligibility requires noninterlaced PNG, more than 4,194,304 samples, and the existing per-image dimensions and byte limits. Layout applies the Store-qualified BLAKE3 verification before offering the encoded pages. The planning turn also validates IHDR before registering the image.

The writer preserves the existing image resource ID, matrix, trim and bleed boxes, and interpolation behavior. It emits one RGB XObject and one soft-mask XObject from small borrowed row prefixes. The opacity pass uses the same Original pages after the first decoder retires. The second decoder retires before the mask stream completes. Resident placement accounting excludes the admitted streamed resource. The output rope still enforces the normal download limit. Partial data remains provisional on refusal or cancellation.

Only one placement per PDF can take this route today, and it must be the first planned raster resource. Other orientations, clipping or card contexts, interlaced PNG, differing intrinsic density, preview fallback, JPEG, GIF, SVG export and PNG export retain their existing handling and quality limits. Larger-than-300-dpi inputs and repeated full sheets need their own bounded resampling or repeatable resource plan.

## Verified

- The isolated live stream owner compiled against the actual native PNG, Work and retirement crates. Its 2481 × 3508 A4 run matched all RGB and opacity samples and retired both passes before completion. Repo run `20261227T133417713Z-26878-o99lq0`.
- PDF.js parsed a reference PDF carrying those exact output planes. It independently checked image dimensions, RGB and mask bytes, compositing opacity over paper, white bleed and TrimBox. Repo runs `20261227T133448735Z-29246-236jb9` and `20261227T133705707Z-37622-8pcf97`. A separate Skia-authored reference passed in `20261227T132622931Z-95521-yjyptx`.
- The same native owner refused terminal Adler corruption after provisional RGB rows and, separately, cancelled between RGB and opacity. Both cases retired all custody. Repo run `20261227T133544171Z-32695-j5c058`.
- These runs did not compile or execute the whole Layout export crate. The seal and the ongoing Pages replay were excluded.

## Mounted Layout verification

Generate the independent PNG and its BLAKE3 address, run the focused native test, then point the PDF.js oracle at the emitted Layout PDF. The mounted test remains pending a native Layout slot. The ignored test is selected explicitly because it writes the full 35 MB A4 fixture.

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/pdf-row-stream"
FIXTURE="$EDITOR/⚙️engine/📤️export/🖼️original-image/pdf-row-stream.json"

repo tools exec --light --language=en node -- "$TICKET/pdf-row-stream-oracle.mjs" "$FIXTURE" "$OUT"

SEMIO_PDF_ROW_FIXTURE_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::original_pdf_stream_preserves_full_sheet_image_and_mask -- --exact --ignored

repo tools exec --light --language=en node -- "$TICKET/pdf-row-stream-oracle.mjs" "$FIXTURE" "$OUT" "$OUT/full-sheet.pdf"
```

The optional host-local probe uses the exact native framework dependencies from its recorded cache lane. Its inputs are the [native harness](pdf-row-owner-probe.rs) and [launcher](pdf-row-owner-probe.py). Without an optional fixture directory it generates the neutral 6×5 fixture. For A4, run the oracle with `--prepare-owner` and pass `$OUT/a4-owner` as the fourth argument to the launcher. Pass `--owner "$OUT/a4-owner"` to the oracle to validate the planes from that isolated run.
