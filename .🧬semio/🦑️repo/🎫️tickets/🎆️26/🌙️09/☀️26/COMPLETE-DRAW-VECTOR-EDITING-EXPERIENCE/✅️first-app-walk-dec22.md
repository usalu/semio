# ✅️ First app walk for Draw (prepared 2026-12-22, never walked)

## How to use
- Stop at the first failing step, note host and language, send it to the report named in the row (all in this folder).
- Walk each host in **en**, then **de**. `mod` = Cmd on macOS, Ctrl elsewhere.
- **J:name** = `🧭️journeys.mjs` covers the step in the browser (`node 🧭️journeys.mjs --serve <url> --locale en|de --output <dir> --journey <name>`). It never ran; see `🧭️user-journeys.md` for its limits and for breaks already known from reading.

## Start
| Host | Command |
|---|---|
| once | `repo run workspace:components -- describe draw --profile prototype` (without it: `Unknown playground variant: draw`, see `🌐️playground-baseline-dec22.md`) |
| browser | `repo ./📜️script.ts dev playground draw react prototype` |
| browser, wgpu | same with `wgpu` |
| native | same with `native` |

The last two forms are read from the request parser, not tried.

## 0. It works at all
| # | Do | Must be visible (en / de) | Owner | J |
|---|---|---|---|---|
| 0.1 | Open | Window with canvas, artboard, layers and properties; no error tab; no raw keys or mixed languages | `🖥️runtime-verification.md` | every journey |
| 0.2 | `r`, drag a box | Rectangle; layer row "Rectangle" / "Rechteck"; tool returns to select | `🌟️drawing-tools.md` | rectangleRecolour |
| 0.3 | `a`, drag the rectangle | It follows the pointer live, stays on release | `↔️direct-manipulation.md` | snappingDrag |
| 0.4 | `mod+z`, `mod+shift+z` | One step back, one forward | `🧭️user-journeys.md` | rectangleRecolour |
| 0.5 | Export document (JSON) | A file downloads or saves and names the rectangle | `🔁️file-exchange.md` | importAndExport and `saved()` in others |
| 0.6 | Reload the page / quit and restart | The rectangle is still there | `🔁️file-exchange.md` | **no** |

## 1. The 20 most used
| # | Do | Must be visible | Owner | J |
|---|---|---|---|---|
| 1 | `o`, drag (Shift: circle, Alt: from centre) | Ellipse | `🌟️drawing-tools.md` | keyboardOnly |
| 2 | Click, Shift-click, drag an empty area | Select, add/remove, marquee | `☑️selection-arrangement.md` | partly |
| 3 | `mod+a`, `mod+shift+a` | All, none; in a text field only the text | `☑️selection-arrangement.md` | effectsAndMask |
| 4 | `delete` | Selection gone, one undo | `☑️selection-arrangement.md` | **no** |
| 5 | `mod+c`, `mod+v`, `mod+shift+v` | Copy offset; in place exactly on top | `🧭️user-journeys.md` | clipboard |
| 6 | `mod+d` | Duplicate, selected | `☑️selection-arrangement.md` | **no** |
| 7 | Handles: resize, rotate | Live preview, one undo | `🎛️transform-handles.md` | **no** |
| 8 | Arrows, Shift+arrows | Small and large step | `⌨️keyboard-nudging.md` | **no** |
| 9 | Fill and stroke colour, width | Canvas updates at once | `🖊️appearance.md` | rectangleRecolour (fill) |
| 10 | `mod+g`, `mod+shift+g` | Group row, then gone | `🧩️ungroup.md` | groupAndUngroup |
| 11 | `mod+]`, `mod+[` (with Shift: all the way) | Order changes on canvas and in layers | `🗂️layer-stacking.md` | **no** |
| 12 | Align left with two selected | Edges line up | `📏️world-arrangement.md` | alignSelection |
| 13 | Wheel/pinch zoom, middle drag, `shift+1`, `shift+2` | Zoom, pan, fit all, fit selection | `🔭️view-and-artboard.md` | zoomAndPan |
| 14 | `b` pencil stroke | Smooth path | `🌟️drawing-tools.md` | pencilStroke |
| 15 | `p` pen: click, drag, close | Curve with handles, closed | `🖊️pen-navigation.md` | penPath |
| 16 | `n`, drag an anchor | Only that point moves | `📐️path-editing.md` | penPath |
| 17 | `t`, click, type `Größe`, Escape; double-click to edit | Text with umlauts, editable in place (user-journeys reports wgpu as broken) | `🔤️text-editing.md` | textInPlace |
| 18 | Layer eye and lock, `mod+shift+h`, `mod+shift+l` | Hidden or dimmed; locked cannot be picked | `☑️selection-arrangement.md` | **no** |
| 19 | Import SVG; export PNG | Shapes appear; image matches | `🔁️file-exchange.md` | importAndExport |
| 20 | Right-click canvas and layer row | Menu, selection unchanged, nothing drawn | `🍔️menu-bar.md` | contextMenus |

## 2. Today's packages
### Selection, transform, layers (`☑️selection-arrangement.md`, `🎚️transform-and-layers.md`)
None of these is in the journeys.
1. Click a group: whole group. `mod`-click: the leaf. Double-click: one level in. Escape: one level out.
2. Alt-click: the layer below. Tab / Shift+Tab: next and previous layer, nothing edited.
3. Alt-drag: the original stays, a copy follows; pressing or releasing Alt while still switches at once. One undo. `mod+shift+d` repeats.
4. Panel: type `100/3`, `+10`, `50%`, `25mm` into X or width; change reference point, lock, unit (px/mm/pt) and steps.
5. Align to artboard and to the key layer (first selected); exact spacing.
6. Layers: drag before, after, into and out of a group; with several selected all move together. Keys: `mod+]`/`mod+[`, `mod+alt+shift+]`/`[`.
7. F2 or double-click a row: name field with the stored name (empty for an unnamed layer); Enter commits, Escape cancels, one undo. Also a boolean operand row.
8. Search field above the layers: matches with their groups; clearing restores. Same in native.

### Other packages
| # | Do | Must be visible | Owner | J |
|---|---|---|---|---|
| S | Drag near another shape; hold `mod` | Guides and snap; none while held | `🧲️snapping.md` | snappingDrag (no guides check) |
| V | Grid, rulers, artboard size; `mod+=`, `mod+-`, `mod+0` | Shown (rulers/grid: browser only per performance notes, check native) | `🔭️view-and-artboard.md` | **no** |
| D | Rounded rectangle, line, polygon, star, arc, spiral | Each draws with its options | `🌟️drawing-tools.md` | **no** |
| P | Union preview, apply, Escape on a preview | Preview edits nothing; apply adds one path | `🪡️path-operations.md` | pathPreview |
| B | `k` brush, `e` eraser | Stroke, then part erased | `🖌️brush-and-eraser.md`, `🖌️painting-comfort.md` | brushAndEraser |
| G | Gradient fill, drag its handles | Live gradient | `🎨️paint-sampling.md` | gradientHandles |
| Y | `i` eyedropper; `mod+alt+c`, `mod+alt+v` | Style transferred | `🖊️stroke-styling-and-style-transfer.md` | styleTransfer |
| E | Blur, shadow, clipping mask, blend mode | Effect on canvas and in PNG | `🎨️effects-rendering.md`, `🎭️compositing.md` | effectsAndMask (blur, mask) |
| A | Keyboard only: draw, pick from the outline, rename | Focus visible, names announced | `♿️accessibility.md` | keyboardOnly, keyboardDrawing |
| R | Viewer role | Nothing can be edited, zoom works | `🧭️user-journeys.md` | viewerRole |
| M | Two users, same drawing | Peer outlines; concurrent delete does not fault | `👥️multi-user.md` | **no** (playground gives one user) |
| L | A drawing with 2 000+ layers: pan, select, search | Stays fluid, no refusal | `🏔️large-drawings.md`, `🚀️performance-pass.md` | **no** |
