# Print fidelity for normal Place Image cards

## Current route

Place Image creates `Frame::Card { card_kind: "image" }`. The PDF/PNG planner sends it to `ExportCards::begin`. That owner requests the linked Original before it plans the card primitives. The retained editor qualifies the request against the Store revision and checks BLAKE3, then the card admission copies the verified pages into a contiguous vector. The exact image card job performs PNG decode and crop. The export card queue inserts an already populated `PdfItem::Image`, a second contiguous RGBA owner, and an encoded PNG preview. This asset reaches the resident placement reducer and does not enter the direct image handoff.

By contrast, `Frame::Image` plans an ordinary item with a link and no raster. It requests its verified Original during fidelity preparation. The PDF source-only branch can admit its paged PNG to the bounded decoder when it is the first raster and the exact 300 dpi full-sheet dimensions match. The PNG encoder still uses the resident path for both frame kinds. Its bounded row-window component has been verified separately.

The existing card route can fall back to a prefetched preview after a reported missing or corrupt Original. The direct ordinary image route refuses corruption. Carry the card's existing refusal or fallback policy through a reroute so a full-fidelity improvement does not silently change card behavior.

## Shared planner slice

`OriginalPngProjection::plain_print_rect` exposes the image and clip rectangles already calculated by the image card's exact Plan. It admits a full source window, neutral opacity and grayscale, forward axes and a rectangular clip. It preserves the authored default contain geometry. A 2481 × 3508 Original and the exact A4 point rectangle have slightly different aspect ratios. The default card therefore has a small physical top and bottom letterbox. Stretch is a distinct setting. The planner tests both cases and rejects partial source windows, rounded clips, grayscale, transparency effects and flips.

The next routing change should retain this geometry in the planned image resource before opening a Card image decoder. The PDF route should keep the card frame's authored offset, projected image size and clip distinct from the page trim. It can reuse the same verified paged stream and mask handoff once it knows the original is noninterlaced and orientation-neutral. The PNG route should use the existing funded row window and sample operations with the actual projected origin, clip intersection and sampled dimensions. It must keep remaining painter shapes in their original order and verify terminal source integrity before emitting IEND.

For authored crop support later, the existing projection's normalized `window` describes which pixels of the full upright source land in its image rectangle. The full-resource image size is the drawn size divided by the normalized window size, and the full-resource origin backs out the window offset. Apply the authored mirror and card placement once, then clip to the exact rounded outline. The initial reroute should leave these styles with the existing card exporter.

The Place Image metadata dimensions come from PNG IHDR. An encoded-size comparison cannot establish that its eXIf orientation is normal, particularly for flips and 180-degree rotations. Classify eXIf through the same retained Original before taking the bounded route. For nonidentity or unavailable orientation evidence, preserve the existing orientation-aware card decoder and its source custody. The source must not open a second remote read merely because the bounded route is unavailable.

## Independent 300 dpi acceptance

The neutral law uses the normal placed image card with default content on exact ISO A4, a verified 2481 × 3508 PNG Original, and no neutralizing replacement crop or forced stretch. The test Original has broad color and alpha swatches and a fine contrast strip. The mounted journey should run normal Place Image and export PDF and PNG from the same document. Verify one completed Original read per planned stream resource, exact A4 page geometry, no downscaled loss, and no successful publication on cancel or unaccepted corruption.

`placed-image-print-oracle.mjs` generates the neutral PNG. It can check the final real PDF with PDF.js for the existing image resource's full sample extent, fractional contain placement, colors, alpha and fine stripes. It independently checks the actual mounted PNG with Sharp for the same painted samples, contrast and 11,811 pixels per metre. The fixture accepts mounted outputs as optional arguments.

The isolated native Card Plan probe passed both contain and stretch cases, styled cases stayed outside the planner, and the emitted rectangles matched independent fit arithmetic. Repo run `20261227T140544215Z-91035-ai44m5`. The independent Skia reference passed PDF.js checks for A4 placement, full image samples, all swatches and stripes. Repo run `20261227T140557898Z-92169-s97hu8`. The full Layout export and the PNG counterpart remain pending. The current patch does not change export dispatch.

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated"
repo tools exec --light --language=en python3 -- "$TICKET/original-png-projection-probe.py" "$EDITOR" "$TICKET"
repo tools exec --light --language=en node -- "$TICKET/placed-image-print-oracle.mjs" \
  "$TICKET/placed-image-print.json" "$OUT/placed-image-print" "$OUT/source-less-png/placed-print-rect.json"
```

Append the mounted `.pdf` and `.png` paths to the oracle command after the feature is wired.
