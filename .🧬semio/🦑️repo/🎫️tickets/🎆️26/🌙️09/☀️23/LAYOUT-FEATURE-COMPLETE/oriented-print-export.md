# EXIF orientation in print exports

An ordinary JPEG frame now paints upright when PDF or PNG export uses the retained Original decoder. The paged codec reads the first real Exif APP1 before the scan, skips unrelated APP1 and feeds the shared TIFF reader through its existing 32-byte funded window. It retains the actual EXIF code. Layout projects the existing sample pages in upright order before print reduction, PDF RGB/alpha emission and PNG sampling. The source count and lookup depth remain bounded by the existing uniform paged-list height. The change needs no second decoded plane and preserves independent authored frame rotation.

The direct PDF passthrough accepts only the already verified canonical JPEG profile. EXIF takes the oriented decoded fallback. Physically rotating the uploaded file and rotating a frame now have separate effects. No changes were made to the picker or the shared orientation helper in this work.

## Placed images and bleed

The Place Image workflow creates an image card. Its fallback already probes the actual EXIF bytes, computes crop and fit in upright dimensions, and samples the original grid in that order. The card host then applies the authored frame rotation and clip. The optimized full-sheet PNG card route requires a funded eXIf-absence witness and neutral geometry before raw row streaming. Cropped or rotated cards use the general card route. PDF writes their transformed image and clip in physical trim coordinates, then translates and clips the complete page content against the configured bleed. PNG clips to the selected raster extent.

[Direct PNG eXIf export](./direct-png-orientation.md) now validates through IEND before selecting the neutral stream and uses the same no-copy raster view when an eXIf source needs ordinary decoding. The mounted fixture includes both before-IDAT and after-IDAT placements. The browser’s standalone SVG consumer and multi-card screen transforms were outside this proof.

## Verification

- The isolated native runner compiled the actual shared raster helper, funded JPEG decoder and Layout sample reordering. Sharp matched every channel for all eight orientations and a cross-page TIFF IFD0 behind an unrelated APP1 in a ninth fixture. The native pointer checks confirmed the same decoded backing. Repo runs `20261227T161116715Z-48918-m1uhbo` and `20261227T161131562Z-49545-rsex0t`.
- The isolated live image Plan sampled rotated EXIF JPEG and PNG crops to the same pixels as Sharp. The actual card placement transform moved the chosen edge sample just beyond the trim, inside the planned bleed. Repo runs `20261227T161345738Z-58245-k3vjem` and `20261227T161402134Z-59190-707xd1`.
- The existing baseline verifier and seven ordinary JPEG decoder regressions passed with the revised codec. Repo run `20261227T161345774Z-58244-d2sdw5`.
- The mounted Layout test covers the actual direct JPEG and cropped, quarter-turned JPEG/PNG card routes across both file formats. Its PDF.js and Sharp oracle checks the page dimensions, exact PDF box geometry, pixels inside bleed beyond trim, and paper outside the card. The mounted test remains queued.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/oriented-print"

repo tools exec --light --language=en node -- "$TICKET/oriented-print-oracle.mjs" "$OUT"
repo tools exec --light --language=en python3 -- "$TICKET/jpeg-baseline-native.py" "$TICKET" "$OUT" "$EDITOR" --orientation
repo tools exec --light --language=en node -- "$TICKET/oriented-print-oracle.mjs" "$OUT" --check
repo tools exec --light --language=en python3 -- "$TICKET/original-png-projection-probe.py" "$EDITOR" "$TICKET" "$OUT"
repo tools exec --light --language=en node -- "$TICKET/oriented-print-oracle.mjs" "$OUT" --card

SEMIO_ORIENTED_PRINT_DIR="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --lib \
  original_image::tests::oriented_print::jpeg_and_png_print_keep_upright_placement_and_bleed -- --exact --ignored
repo tools exec --light --language=en node -- "$TICKET/oriented-print-oracle.mjs" "$OUT" --mounted
```
