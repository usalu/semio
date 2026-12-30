# Direct PNG EXIF in print exports

An ordinary PNG frame now honors its authenticated eXIf orientation in PDF and PNG exports, including declarations after IDAT. The paged codec consumes the first eXIf during its funded chunk checksum walk and makes the typed orientation available after complete raster validation. Layout reads the source in upright order before reduction and output. The view retains the same decoded pages.

A neutral direct row path must now reach validated IEND and find exact dimensions, no interlace and no eXIf. The single-source PDF and PNG paths continue the same decoder and its IDAT range owner in row mode. Deferred PDF and PNG archive planning returns those exact pages and retires the witness before marking the resource for later exact Original replay. When eXIf or interlace makes the row path ineligible, the existing ordinary decoder receives the same original pages and produces the upright raster view. CRC failures stop before any output receives that Original. Cancellation retires all pending pages and scratch through the existing retained close path.

This preserves the existing source, orientation fallback and output caps. No picker changes were needed. The placed-card pipeline continues to use its existing eXIf absence gate and ordered crop transform.

## Verification

- The isolated native runner compiled the actual PNG codec and Layout dispatch. It exercised retained paged metadata, EXIF before and after IDAT, exact donor pointer and contents on fallback, deferred PDF and PNG markers, late CRC corruption, and early cancellation. Neutral single promotion emitted the expected pixels in the bounded forward PNG and separated PDF color and alpha owners. Repo run `20261227T162302538Z-93935-0u38z5`.
- Sharp independently rotated the untagged neutral source and matched every channel from both eXIf placements. Repo run `20261227T162241440Z-92145-17cfcs`.
- Adjacent clipped card PNG, deferred PDF and multi-page PNG ZIP exact-entry smoke tests passed. Repo run `20261227T162337133Z-96987-jyrbbt`.
- The existing [mounted orientation and bleed test](./oriented-print-export.md) now includes ordinary PNG before-IDAT and after-IDAT outputs in both formats. It remains queued for the next native Layout build.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/oriented-print"
repo tools exec --light --language=en node -- "$TICKET/oriented-print-oracle.mjs" "$OUT"
repo tools exec --light --language=en python3 -- "$TICKET/pdf-row-owner-probe.py" \
  "$EDITOR" "$TICKET" "$TICKET/pdf-row-owner-probe.rs" "$OUT" --direct-png-orientation
repo tools exec --light --language=en node -- "$TICKET/oriented-print-oracle.mjs" "$OUT" --png-direct
```
