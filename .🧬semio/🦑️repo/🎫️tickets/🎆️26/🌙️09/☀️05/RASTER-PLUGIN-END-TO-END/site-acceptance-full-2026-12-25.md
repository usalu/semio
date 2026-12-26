# Full list on 6179, version 2 page (2026-12-24 about 22:40 to 12-25)

Built-in browser of the desktop app, 127.0.0.1:6179, background pane, busy machine, images generated in the page, 500×500 or smaller. One run each.

## Stops the plugin
| Trigger | Message |
| --- | --- |
| a refused command, then an import (Actions › Set Active Example without argument → PNG import) | `InvariantViolated: typed producer changed its original action storage or factory` |
| Filter = Blur, amount 5, Apply on a 700×700 layer | `Raster owned map reached Drop before every entry and page backing was explicitly retired`, `owned-map/🦀️.rs:303` |
| (first 6179 build) 1000×1000 JPEG import; not repeated on this one | length prefix, `atomic-actor-send.rs:55` |

## Hangs
- Cancel during a 700×700 import: "Cancelling · 2240 units" for more than 3 minutes, every later edit queues; a reload recovers.
- Once "has not answered Hover for 70 s — later input waits for it" after scripted pointer moves; it cleared by itself.

## Tools (key, then a real click or drag)
| Works (recorded in History) | Notes |
| --- | --- |
| brush b, eraser e, magic eraser shift+e, bucket g, gradient shift+g | |
| clone s, heal j (source by Alt-click), smudge r, dodge k, burn shift+k | |
| eyedropper i (foreground changed), text t (typed, ⌘Return), shape u | the composite is blank while the text box is open |
| rectangle m and ellipse o selection (outline shown), wand w | on a shape layer a selection drag shows nothing |
| move q (moved the selected pixels), free transform shift+t (handles shown), crop c (Return applied after some seconds, "Change canvas") | transforms not measured for accuracy |
| **pencil p** | the stroke after p was recorded as a **brush** stroke (6 s after the key) |
| **lasso l** | not tested: only a straight drag was possible |
| select layers v, zoom z | not checked (nothing to record) |

A tool key followed by a stroke often paints with the previous tool (`site/tool-key-timing.js`).

## Filters, adjustments, blend, mask
- Invert, Grayscale, Flip horizontally: work. Blur: stops the plugin (above).
- **Brightness and Contrast ignore the typed amount**: History says "Brightness 0", "Contrast 0" although the field showed 40 and 60.
- Adjustment layer "Brightness/Contrast" can be added; its Brightness field falls back to 0 after typing 60 and the export does not change.
- Blend mode (Multiply) and Layer mask switch on; their pixel effect was not compared.
- The other filters and adjustment kinds: not tested.
- The Inspection panel faulted twice on its 128-node limit.

## Exports of a 300×300 image
| Format | Result |
| --- | --- |
| PNG, BMP, WebP, SVG | pixel-exact (0 of 90,000 differ) |
| JPEG | mean error 3.1 |
| GIF | mean error 12 (256 colours) |
| TIFF, PDF | file with a valid header; contents not checked |
| JSON | `raster.document` |

## Freeze times on a 700×700 layer
See `notes-pixel-operation-turns-2026-12-24.md`.

## Archive, second tab, German (same build)
- Export Document, wipe storage, Import Document (image, filtered, with an adjustment layer, 363 kB): exported PNG identical, 0 pixels differ.
- Second tab shows the waiting notice (that it takes over was checked on the first 6179 build).
- German: menus, panels and Settings translated; switching back to English works.

## Fast switching
**15 minutes of real work were not done.** What was run:
- 15 minutes of scripted random keys, gestures, undo and redo (931 steps): the plugin did not stop, but from about 4 minutes on it "has not answered an interaction" (683 s and counting at the end), later selections were refused `actor-document-port.capacity`, and "Cancel command" only moved on to the next stuck one. A reload recovered. **This build records no scripted stroke at all** (467 sent, none in History), so the run says nothing about painting; whether real input can provoke the hang is not known.
- About half a minute of real keys and drags without pauses: no hang, no stop. **All nine recorded strokes were brush strokes** although e, g, p, m and v were pressed in between: the rectangle-selection drag and the bucket click painted. Some strokes were refused `paintStroke … completion-unconfirmed`.
