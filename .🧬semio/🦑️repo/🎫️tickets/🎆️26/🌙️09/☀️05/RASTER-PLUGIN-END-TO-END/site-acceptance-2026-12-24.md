# ✅️ Acceptance run of the static website (l2)

For raster-site: go through it top to bottom in the built site. Tools, keys and names are read from l2's source; no expectation here has been observed yet. Note per row: pass, fail (what happened), or not there. Also note any console error.

Test images: flat and noisy (grainy photo) PNG and JPEG at 500², 1000², 3000²; one JPEG with EXIF rotation; one animated GIF; one WebP, BMP, TIFF.

## A. Loading and staying

| # | Do | Expect |
| --- | --- | --- |
| 1 | Open the site 15 times on an empty origin (clear site data each time) | 15 of 15 reach the editor; a progress bar while loading; never an empty window |
| 2 | Reload once | Loads from cache, faster than the first visit |
| 3 | Open the Demo example | Picture and layers appear; no "made no progress" or "WorkLimit" message |
| 4 | Paint, reload | The same document with the stroke, the same undo history |
| 5 | Paint on the Demo, close the tab, open again | The same picture (large document, over 1 MiB) |
| 6 | Open a second tab while the first is open; paint in one; reload the other | Both usable; after reload the other shows the saved document; nothing lost. Live mirroring is not promised |
| 7 | Sync tab of the side panel | One sentence that this site keeps documents in the browser; no hub, folder or remote target |

## B. Import

| # | Do | Expect |
| --- | --- | --- |
| 8 | Import flat and noisy 500², 1000², 3000² (file dialog) | One new layer each; progress visible; editor stays responsive; no crash, no lost tab. **Noisy 500² and larger failed natively by using up the copy allowance: check first** |
| 9 | Paint on each imported photo | Stroke appears at once |
| 10 | Drop a file onto the canvas | Same as 8 |
| 11 | EXIF JPEG; animated GIF; WebP, BMP, TIFF | Upright; first frame only; each opens as a layer |
| 12 | Import a broken or unsupported file | A readable message; the document is unchanged |

## C. Tools (key: what to see)

| # | Tools | Expect |
| --- | --- | --- |
| 13 | Select Layers V, Move Q, Free Transform Shift+T, Crop C | Layer picked, moved, scaled and rotated, canvas cropped; each one undo step |
| 14 | Marquee M, Ellipse O, Lasso L, Wand W; Ctrl/⌘+A, Ctrl/⌘+D, Ctrl/⌘+Shift+I, Shift+A | Selection outline matches; painting stays inside; all, none, inverted, opaque pixels |
| 15 | Brush B, Pencil P, Eraser E, Magic Eraser Shift+E; `[` `]`; size, opacity, hardness, colour; X swaps colours | Soft and hard edges as set; eraser gives transparency |
| 16 | Bucket G, Gradient Shift+G, tolerance | Fill stops at edges; gradient from foreground to background |
| 17 | Clone S, Healing J, Smudge R, Dodge K, Burn Shift+K | Visible local effect under the pointer only |
| 18 | Sample Color I, Zoom Z, Pan (hold Space), navigator | Colour taken from the picture; view moves, document unchanged |
| 19 | Text T: type, finish; edit again | Text layer, editable; Esc discards typing |
| 20 | Shape U: each shape kind; edit | Shape layer, editable; "Turn into Pixels" makes it paintable |
| 21 | 20 short strokes without pause | All 20 appear; undo removes them one by one in order |

## D. Layers, masks, filters, styles

| # | Do | Expect |
| --- | --- | --- |
| 22 | Add, delete, duplicate (Ctrl/⌘+J), rename, reorder by drag and Ctrl/⌘+Shift+↑↓, Ctrl/⌘+Alt+↑↓ | Order and names as done; thumbnails follow |
| 23 | Multi-select (Alt+Shift+↑↓), group Ctrl/⌘+G, ungroup Ctrl/⌘+Shift+G, merge Ctrl/⌘+E, merge down, flatten | Picture unchanged by grouping; merge and flatten keep the look |
| 24 | Visibility, lock, opacity, every blend mode | Canvas updates at once; a locked layer refuses edits with a message |
| 25 | Mask from selection; paint on the mask with mask value | Hidden and shown as painted; target switches between layer and mask |
| 26 | Each filter (blur, sharpen, brightness/contrast, levels, curves, hue/saturation, colour balance, grayscale, invert, sepia, threshold, posterize, noise, emboss): change parameter, Esc, apply | Preview while adjusting; Esc discards; apply is one undo step |
| 27 | Drop Shadow Shift+S, Outline Shift+O | Style appears, can be edited and turned off |
| 28 | Image: resize, canvas size, rotate, flip | Size and picture as chosen |

## E. History

| # | Do | Expect |
| --- | --- | --- |
| 29 | Make 60 different edits, undo 50 (Ctrl/⌘+Z), redo 50 (Ctrl/⌘+Shift+Z) | Every step back and forward, same picture at the end; no freeze |
| 30 | History panel: jump back, then edit | State matches the entry; later entries replaced |

## F. Export (compare each with the canvas)

| # | Do | Expect |
| --- | --- | --- |
| 31 | PNG, also scaled to 50 % and to a width | Same picture, transparency kept, size as asked |
| 32 | JPEG quality 1 and 100 | Transparency filled with the background colour |
| 33 | SVG, PDF | Opens in a browser / PDF viewer and shows the picture; loss notices if any are readable |
| 34 | WebP, TIFF, BMP, GIF | Opens elsewhere; GIF has fewer colours |
| 35 | Export Document, then Import Document on an empty origin | The same layers, masks and history |

## G. Language and keyboard

| # | Do | Expect |
| --- | --- | --- |
| 36 | Switch to German, then English; repeat 19, 26 and a refusal message | No untranslated or mixed text, no raw codes |
| 37 | Shift+? | Shortcut overview in the chosen language; the Esc row may read "Set Filter Parameter" (known) |
| 38 | Keyboard only: reach toolbar, layers, inspector, export; choose a tool, add and rename a layer, export PNG | Visible focus, no trap, everything reachable |
| 39 | Screen-reader names of canvas, tools and layer rows (accessibility tree) | Each has a name in the chosen language |

## Not in this build (do not report)

Tiles, partial images, pen, PSD, content-aware fill, quick mask, symmetry and pattern fill, export profiles, sharing and collaboration, a folder on the user's disk.
