# Raster browser checklist (2026-12-23)

Built from the `notes-*-phase3-2026-12-23.md` files, `backlog-second-feature-wave-2026-12-23.md` and the plugin source. Nothing below has been run in a browser.

## How to use
- Run every item in **English and German**: visible text, accessible names, notices. DE labels are given as "EN / DE".
- After every editing item: one undo (`mod+z`), one redo (`mod+shift+z`).
- Scripts drive the **React** host only. Repeat items marked *wgpu* by eye there.
- **Mounted** means registered in source as read on 2026-12-23. It does not mean compiled or working. "no" items are expected to be missing: do not report them as failures.
- **Script**: `C:name` is `bun 🔬️raster-checks.ts <address> name`. `W` is `🔬️raster-browser-workflow.ts` (flags `P` = `RASTER_CHECK_POINTER_TOOLS=1`, `M` = `RASTER_CHECK_MASK_POINTER=1`, `I` = `RASTER_CHECK_INVERT_FILTER=1`). `A` is `🔬️raster-archive-workflow.ts`. "by eye" has no script; "part" means the script covers only some of the item.
- Limits that affect results: all images of a document together hold about 2.3 megapixels, so `C:speed-4000` and `C:cancel-import` (4096 × 4096) cannot pass yet. BMP, TIFF and WebP export is refused above about 6.2 megapixels.

## 1. Open
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 1.1 | Open the app | Composite and Navigator show the Demo (Backdrop, Brighten); no startup error | C:windows, W | build | yes |
| 1.2 | Choose each example / Beispiel: Demo, Emblem Study / Emblemstudie, No example / Kein Beispiel | Layers and pixels switch; switching back gives identical pixels | C:examples, W | build | yes |
| 1.3 | Open Artifact / Dokument, Catalogue / Katalog, Masks / Masken, Inspection / Inspektion | Each panel shows rows or its empty text | C:windows | build | yes |
| 1.4 | Switch to the viewer | Image and navigator render | C:windows | build | yes |
| 1.5 | Press every tool key: `v q shift+t c m o l w b p e g shift+g s j r k shift+k i t u` | The tool is selected and named in the current language | C:keyboard-en, C:keyboard-de | build | yes |
| 1.6 | Open the command palette, search every entry of `shortcuts.json` | Found under its EN and DE name | C:keyboard-en, C:keyboard-de | build | yes |
| 1.7 | `mod+=`, `mod+-`, `shift+0`, `mod+0`, `shift+1`; hold Space and drag; middle-button drag; wheel | Zoom in, out, actual size, fit; pan; no collision with browser or shell keys (*wgpu* too) | by eye (palette names: C:keyboard-*) | geometry | yes |
| 1.8 | Zoom tool: click, alt-click, drag a rectangle | (backlog) | — | geometry | no |

## 2. Paint
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 2.1 | Brush (`b`), drag on a pixel layer | Live stroke, then committed pixels; one history step | W, A, C:stroke-persistence | colour | yes |
| 2.2 | Size, opacity, hardness sliders; `[ ]`, `shift+[` `shift+]` | Brush outline and stroke follow | by eye (part: C:keyboard-*) | colour | yes |
| 2.3 | Pencil (`p`) | Committed edge is hard (preview is antialiased) | by eye | colour | yes |
| 2.4 | Foreground, background, `x`, `d`, swatches, recent colours | Colours change; recent gets the colour after a stroke or fill | by eye (part: C:keyboard-* swap) | colour | yes |
| 2.5 | Sample colour (`i`); in mask mode sample on the canvas (*wgpu* too) | Sets brush colour, or the mask value; pixels unchanged | W+P, W+M | colour | yes |
| 2.6 | Bucket (`g`), tolerance | Fills the connected region inside the selection | W+M (mask only) | colour | yes |
| 2.7 | Gradient (`shift+g`): drag; linear, radial, stops, dither; arrows, Shift, Enter, Escape | One gradient per release; Escape discards | by eye | colour | yes |
| 2.8 | Paint on a locked layer | Refused with a notice (*wgpu* too) | by eye | colour | yes |
| 2.9 | A large stroke, speed on 1000 × 1000 | Stroke follows the pointer; progress and cancel on long work | C:speed-1000 | build | yes |
| 2.10 | Pen pressure, brush presets (`.` `,`), lock transparent pixels | (backlog) | — | colour | no |

## 3. Erase
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 3.1 | Eraser (`e`), from key and from the toolbar | Preview shows transparency; alpha removed | W+P | colour | yes |
| 3.2 | Delete or Backspace with a pixel selection; with none | Clears the selected pixels; otherwise deletes the layer | C:keyboard-* (layer case) | colour | yes |
| 3.3 | Magic eraser | (backlog) | — | colour | no |

## 4. Undo
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 4.1 | Undo and redo a stroke (History / Undo, Redo, or keys) | Exact pixels before and after | W, C:keyboard-* | build | yes |
| 4.2 | Drag a number field of an adjustment, press Escape; then type and leave the field | Escape writes nothing; leaving writes one history row | by eye | colour | yes |
| 4.3 | Undo a transform of a selection | Pixels return; the moved selection **stays** moved | by eye | geometry | partly (selection restore: no) |
| 4.4 | Change a view switch (rulers, grid), undo | The switch is not undone (session setting) | by eye | geometry | yes |

## 5. Layers
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 5.1 | Add layer from the catalogue; duplicate (`mod+j`); delete | Row and composite follow | part: C:keyboard-* | content | yes |
| 5.2 | Rename with F2 or in place, and in the inspector | Undoable | part: inspector rename in most checks | content | yes |
| 5.3 | Visible, locked, opacity, blend mode (16) | Composite follows; locked layer's fields disabled with a hint | C:blend-modes (blend) | content | yes |
| 5.4 | Drag a row to reorder; onto a group | Order and picture follow | C:layers-drag-reorder, C:layers-drop-into-group | content | yes |
| 5.5 | Multi-select (click, `alt+shift+arrows`), move up and down, to top and bottom | All selected layers move | C:layers-multi-select, C:layers-move, C:keyboard-* | content | yes |
| 5.6 | Group (`mod+g`), ungroup (`mod+shift+g`) | Picture unchanged | C:layers-group-ungroup | content | yes |
| 5.7 | Merge Selected Layers / Ausgewählte Ebenen vereinen (`mod+e`), Merge Down, Flatten | Picture unchanged; merge needs adjacent, visible, normal, unlocked | C:layers-merge (merge selected) | content | yes |
| 5.8 | Clipping mask / Schnittmaske | Composite and export clip; row is marked; adjustment layer cannot be a clipping base | by eye | geometry | yes |
| 5.9 | Mask: add, enable, invert, link, position fields; Mask From Selection; paint target Mask | Mask hides pixels; undo restores; retouch on a mask is refused with a notice | W+M | colour | yes |
| 5.10 | Merge any selected set; thumbnails; history panel; layer styles | (backlog) | — | content | no |

## 6. Selection
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 6.1 | Marquee `m`, ellipse `o`, lasso `l`, wand `w`; modes replace, add, subtract, intersect | Outline matches; painting stays inside | part: W+M (wand) | geometry | yes |
| 6.2 | `mod+a`, `mod+d`, `mod+shift+i` | Select all, none, invert | C:keyboard-* | geometry | yes |
| 6.3 | Colour range, grow, shrink, invert, feather, radius field | Exact pixel regions | C:selection-refinement | geometry | yes |
| 6.4 | Border Selection / Auswahlrand | Ring of the radius | by eye | geometry | yes |
| 6.5 | Copy, cut, paste a layer; paste a system image | Pixels identical; one undo per paste | C:clipboard-layer, C:clipboard-system-image | content | yes |
| 6.6 | Select the opaque pixels of a layer | (backlog) | — | content | no |

## 7. Move and transform
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 7.1 | Move `q`: drag a layer; drag selected pixels; arrows 1 px, Shift 10 px | Moves; one step each | by eye | geometry | yes |
| 7.2 | Free transform `shift+t`, layer and selection: 8 handles, rotate outside corners, Ctrl-drag skew, pivot presets, Shift, `h` `v`, `,` `.`, Tab, Enter, Escape | Enter applies one history step; Escape cancels, also right after a selection drag | by eye | geometry | yes |
| 7.3 | Flip buttons (React); *wgpu* Apply, Cancel and flip chips with pointer, Tab, Enter/Space | A mouse-only user can commit and cancel; chips have no screen-reader nodes yet | by eye | geometry | yes |
| 7.4 | Inspector: X, Y, scales, rotation, horizontal shear, vertical skew, pivot, keep proportions | Applied on commit; vertical skew reads 0 | by eye | geometry | yes |
| 7.5 | Crop `c`: handles, Enter, Escape | Starts at the canvas; Enter commits | by eye | geometry | yes |
| 7.6 | Crop to selection and by numbers; rotate 90°; resize pixels | Matches sharp; undoable | C:crop (crop only) | geometry | yes |
| 7.7 | Nothing selected: Canvas Size / Leinwandgröße (each anchor, constrain); Image Size / Bildgröße (each resampling), cancel | Canvas frame visible, outside dimmed; guides scale; cancel commits nothing | by eye | geometry | yes |
| 7.8 | View / Ansicht: rulers, grid, spacing, guides, snapping; drag a guide from a ruler and back; numeric guides; snap while moving, scaling, cropping | Guides are undoable, switches are not | by eye | geometry | yes |
| 7.9 | Move tool picks the layer under the pointer | (backlog) | — | geometry | no |

## 8. Text and shapes
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 8.1 | Text `t`, click, type, include IME composition; `mod+Enter`, Escape, blur | Commit, cancel, commit. While typing `b e t u x d o [ ]` and Space type and switch nothing (*wgpu* too) | by eye | content | yes |
| 8.2 | Family, size, weight Regular/Bold (Normal/Fett), italic (Libertinus Serif only), alignment, colour, line height, box width; reopen on canvas | Each undoable; bold is heavier without collisions or filled counters (Anta, Libertinus, italic). The canvas text field shows bold as regular (known) | by eye | content | yes |
| 8.3 | Turn into pixels / In Pixel umwandeln; paint before and after | Before: refusal notice; after: paints | by eye | content | yes |
| 8.4 | Shape `u`: draw each kind; fill, stroke, stroke width, radius | Preview equals the added shape | by eye | content | yes |
| 8.5 | Polygon sides slider (3 to 64) and inspector Sides / Seiten; enter 2 and 65 | Refused outside 3 to 64; layer keeps its place | by eye | content | yes |
| 8.6 | Change Shape / Form of an existing layer | Changes in place; a line gets a stroke in the fill colour; undo restores kind | by eye | content | yes |
| 8.7 | Stroke selection / shape outline with the current colour | (backlog) | — | geometry | no |

## 9. Adjustments
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 9.1 | Add each adjustment layer: brightness/contrast, levels, curves, hue/saturation, colour balance, threshold, posterize, noise | Composite changes; layers below are not rewritten | by eye | colour | yes |
| 9.2 | Every parameter; Tab, Enter, Escape; curve points add, edit, remove; levels channel; histogram | Typing previews, commit is one row; histogram shows | by eye | colour | yes |
| 9.3 | Destructive filters with and without selection; invert, grayscale, clear, flips | Only selected pixels change | W+I, C:selection-refinement (invert) | colour | yes |
| 9.4 | Filter a large image (above 2^19 pixels) | "Preview at reduced resolution" / "Vorschau in reduzierter Auflösung"; preview has no progress or cancel (known) | by eye | colour | yes |
| 9.5 | Drag points on the curve | (backlog) | — | colour | no |

## 10. Retouch
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 10.1 | Clone `s` and heal `j`: Alt-click source, `S` at the pixel cursor (React), Alt+Enter (*wgpu*) | Source cursor shows; without a source a notice | by eye | colour | yes |
| 10.2 | Smudge `r`, dodge `k`, burn `shift+k` with each tonal range | One undo step per stroke | by eye | colour | yes |
| 10.3 | Retouch on a locked layer, with a selection, with mask target | Notice; stays in the selection; refused | by eye | colour | yes |

## 11. Import
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 11.1 | Import Image / Bild importieren: PNG | Centred new layer "Imported Image", equal pixels | W, C:export-png and layer checks | content | yes |
| 11.2 | JPEG, rotated EXIF JPEG, animated GIF | Equal to sharp; upright; first frame only | C:import-jpeg, C:import-jpeg-orientation, C:import-gif | content | yes |
| 11.3 | BMP, TIFF, WebP (lossy, lossless, alpha) by picker and paste | Added as layers | by eye | content | yes |
| 11.4 | Animated WebP, CMYK TIFF, other unsupported variants | A clear EN/DE message | by eye | content | yes |
| 11.5 | Cancel a running import | Document unchanged | C:cancel-import (limit, see top) | content | yes |
| 11.6 | Drop an image file onto the canvas | (backlog) | — | content | no |
| 11.7 | Embedded colour profile to sRGB, 16 to 8 bit | (backlog) | — | content | no |

## 12. Export
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 12.1 | Export PNG / PNG exportieren | Equals the sharp composite; canvas rectangle | C:export-png, W | content | yes |
| 12.2 | Export JPEG with and without quality and background | White default; options applied | C:export-jpeg, C:export-jpeg-options | content | yes |
| 12.3 | Export BMP, TIFF, GIF, WebP; open each file | Correct image; GIF 252 colours, under half opaque is transparent | by eye | content | yes |
| 12.4 | Progress, cancel, too large | Stage label, nothing downloaded after cancel, refusal notice | by eye | content | yes |
| 12.5 | Export with scale | (backlog) | — | content | no |

## 13. Save
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 13.1 | Export Document after painting | `.semio-archive` downloads and decodes | W, A, C:stroke-persistence | build | yes |
| 13.2 | Cancel a running archive export | No file, document unchanged | C:cancel-archive-export | build | yes |
| 13.3 | Long stroke and 100 strokes, then save | All kept | C:stroke-persistence | build | yes |
| 13.4 | Local folder document: import, paint; delete one blob file | Folder holds the images; the missing one shows as pending | by eye | build | yes (not run anywhere) |

## 14. Reopen
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 14.1 | Import Document… in a fresh page | Identical pixels; still editable | W, A, C:stroke-persistence | build | yes |
| 14.2 | Reload the page | Text and shape layers, masks, guides and clipping survive | part: C:stroke-persistence (pixels) | build | yes |
| 14.3 | Reload, then undo a selection transform | Selection is not restored (known) | by eye | geometry | no |
| 14.4 | A session config stored before `shapeSides` | Refused by the decoder; reset the raster session config | by eye | content | yes |

## 15. Two windows on one document
| # | Action | Expected | Script | Owner | Mounted |
| --- | --- | --- | --- | --- | --- |
| 15.1 | Both paint | Both strokes arrive in both | by eye | build | yes |
| 15.2 | Each changes a different parameter of one adjustment layer | Both changes arrive | by eye | colour | yes |
| 15.3 | Add a text or shape layer in one | Appears in the other | by eye | content | yes |
| 15.4 | Import in one | The other loads the image (shared images, never run against a hub) | by eye | build | yes |
| 15.5 | Both type on canvas | Known risk: one canvas text field per window process | by eye | content | yes |
| 15.6 | Conflict display for several users | (backlog) | — | build | no |

## 16. Device memory and picture bounds (after a build with `port-ui-memory.patch`)

Real devices where possible: emulation on a Mac may read a phone as a tablet.

1. Desktop: import a 2364 × 1773 JPEG. It is imported as is.
2. Phone: import the same file. A notice names its size and the limit and offers about 2222 × 1666; nothing is imported until the offer is pressed.
3. Phone held sideways, reload, repeat step 2: same offer.
4. Tablet (also an iPad in desktop mode): 2364 × 1773 is imported as is; a 3000 × 2600 picture is offered smaller. On a desktop the 3000 × 2600 picture is imported as is.
5. Phone, after step 2: duplicate the layer, merge down, save, reload. Record whether `plugin.actor-trapped` or `memory allocation … failed` appears; this is not proven to pass.
6. Desktop and tablet: repeat step 5 with two 4 MP layers and record the worker's memory.

## Not covered by these three scripts
`🔬️raster-layer-stack.ts` still expects the old label "Import PNG" (now "Import Image"); it was not part of this update.
