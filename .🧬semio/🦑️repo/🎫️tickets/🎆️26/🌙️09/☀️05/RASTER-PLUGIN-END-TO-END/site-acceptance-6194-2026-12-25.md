# Acceptance on 6194 (component and page from the 03:21 freeze), 2026-12-25

Built-in browser, 127.0.0.1:6194, background pane. Images made in the page. "4 MP photo" = 4000×3000 JPEG, 6.4 MB, noisy pattern, scaled to 2364×1773 on import. Pixel values from PNG export. Helper: `site/acceptance-harness.js`.

## A. Loses work or kills the plugin

### Verdict: not publishable with large photos

| case | result |
| --- | --- |
| 4 MP photo into an empty document | **intermittent**: 1 trap in 3 tries (`WorkLimit: original close demand exceeds the remaining Source grant`), 2 ok in 18 to 19 s |
| 4 MP photo into a document with a 700×700 image | **fails 2 of 2**: trap `OwnershipLimit: step demand exceeds what the finite stock can ever supply`; second try stuck over 3 min ("has not answered Set Composite Viewport"), Cancel then traps |
| second 4 MP photo into a document with one | **fails**: stuck 196 s ("has not answered importPngFile"), "Cancel command" traps |
| Add Layer + Merge Down on the rotated 4 MP photo | **fails**: `mergeDown refused: completion-unconfirmed`, then wasm `unreachable` |
| reload after each trap | works, the document came back (up to 3 min) |
| cancel an import as soon as Cancel appears | cancels, but **every later import then does nothing, without a message, until reload** (3 of 3 tries; after reload it works) |
| cancel midway / near the end | not tested (blocked by the line above) |
| brush stroke after a cancel | works |

### Works
| case | result |
| --- | --- |
| Invert, Blur 5, Rotate 90° on the 4 MP photo | applied, 30 to 70 s including export |
| filters on 700×700: Invert, Grayscale, Clear, Flips, Contrast, Gamma, Posterize, Blur 5, Sharpen | applied, no trap |
| Set Active Example (Sunset), then import 700×700 | pixel-exact |
| Set Active Example with no example chosen | refused (`missing field example_id`), no message seen after 20 s |
| Export Document, wipe, Import Document (512×512, photo and stroke) | pixel-exact |
| undo across a reload | works, but the first one or two ⌘Z had no effect |
| second tab | waits with the notice |

### Also seen
- Export of a document with no visible pixels: refused (`raster.export-no-visible-pixels`), no message seen.
- One `retained surface render fault` in the Inspection panel while the Colour balance filter was chosen.
- No progress shows for the first 9 to 13 s of a 4 MP import.
- Band theory: the trap once followed the progress band (which shrinks the canvas and sends a viewport command) by 1 s. A run with the band taken out of the layout succeeded, but so did the next run without that change. Not established.

### Not tested
Flatten and layer merging on a small image (my helper gave no usable result), resize and scale transform on the 4 MP photo, Brightness / Threshold / Levels in the filter sweep (helper could not select them; Curves, Hue/Saturation, Colour balance, Saturation and Noise ran at neutral defaults), two 4 MP photos then reload (the second never arrived).

## B. Huge images (each into an empty document)
| file | result |
| --- | --- |
| 4000×3000 JPEG | see A: intermittent trap |
| 4000×3000 PNG, 10 MB | **plugin traps** after 14 s (`OwnershipLimit`) |
| 6000×4000 JPEG, 4.3 MB | **dropped without a message** (band 9 to 13 s, then nothing); a 300×300 import works afterwards |
| 6000×4000 PNG, 25 MB | **dropped without a message**, no band at all |

## C. Exports and tools (300×300 imported image)
| format | compared with the source |
| --- | --- |
| PNG, BMP, WebP | identical |
| JPEG | mean difference 2.67, max 45 |
| GIF | mean difference 11.96, max 49 (palette) |
| TIFF, SVG, PDF, JSON | written (360 154 / 84 745 / 268 385 / 37 518 bytes); content not compared, the browser cannot decode them |

Tools by key: brush, eraser, gradient and bucket worked. A pencil stroke was once `refused: completion-unconfirmed`; in a fast run without pauses several strokes never reached History. Shape and text showed an outline, nothing was drawn within 8 s (not concluded). One `window-transient.admission: transient publication generation is stale` refusal. German, masks, blend modes, selections menu: not run on this build (German was fine on 6193).

## D. 15 minutes of mixed work
Not run: the faults above come first.

## E. No WebGPU, German locale
Read, not run (the built-in browser has WebGPU and an English locale). The loader picks German or English from the browser's languages, and shows both if it is neither. Without usable WebGPU it says so in that language before loading and offers "Try anyway"; its 5 cases (`site/drawable-cases.json`) passed earlier in a page.
