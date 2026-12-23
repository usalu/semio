# 🧾️ Draw completeness audit against vector editors (2026-12-22)

Read-only audit, refreshed on the evening of 2026-12-22 from the ticket reports and by grep. Nothing was built, compiled, tested or run; only this file was changed. Other agents were still writing code and reports during the refresh, so line numbers may have moved by a few lines.

## Method and reading of the states

- Reference set: everyday and professional features of Illustrator, Figma, Inkscape and Affinity Designer, as known from their public behaviour. The list is my knowledge, not a fetched source.
- Plugin root `D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`. `S` = `D/🏅️standards/🔖️1/🪆️subsets/✳️any`. Editor `E` = `S/✏️editor`. Commands `C` = `E/🎮️commands`. `CP` = `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down`.
- `F` = `🧰️framework`. `R` = `F/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`.
- Reports read: every report of 2026-12-22 in this folder, including those added or extended during the refresh (`🎚️transform-and-layers`, `♿️accessibility`, `👥️multi-user`, `🎨️effects-rendering`, `📖️pdf-export`, `🔤️text-editing`, `🔤️fonts-plan`, `🧵️integration-review-dec22`, `🍔️menu-bar`, `✅️first-app-walk-dec22`).

States (each was checked against the code by grep; reading code proves presence, not behaviour):
- **written (untested)**: code exists at the cited place. Not compiled, not run, so never "working".
- **tested (TS only)**: a report records a passing run of the named TypeScript test. It covers that test's part only. No Rust file of the draw work has been compiled.
- **partial**: some of the feature exists; the evidence says what is missing.
- **planned**: a report designs or names it, or only an uncalled building block exists; a user cannot reach it.
- **missing**: no code and no report plans it, as far as the search shows.

## 1. Tools (14 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 1 | Selection tool (marquee, V) | written (untested) | `CP/🛠️canvas-tool/🦀️.rs:247` (`start_marquee`); key `v` `E/🛂️manifest/🦀️.rs:788` |
| 2 | Direct selection (A) | written (untested) | `CP/🛠️canvas-tool/🦀️.rs:87`; `selectDirect` key `a` `E/🛂️manifest/🦀️.rs:790` |
| 3 | Pen tool (P) | tested (TS only) | `CP/🖊️pen-draft/🦀️.rs:193`, `S/🧬️schema/🧮️geometry/🖊️pen/`. Passed centrally per `🖌️brush-and-eraser`: `🖊️pen` geometry only; the tool itself not run |
| 4 | Pencil (B), freehand with fitting | written (untested) | `S/🧬️schema/🧮️geometry/〰️fitting/🦀️.rs:161` (`StrokeFitter`). The TS `〰️fitting` run had one failure; the corrected expectation was not rerun |
| 5 | Rectangle, ellipse, line | written (untested) | Utilities `E/🛂️manifest/🦀️.rs:797`-`800` |
| 6 | Rounded rectangle, polygon, star, arc, spiral | tested (TS only) | `S/🧬️schema/🧮️geometry/🌟️generators/🦀️.rs:146`; utilities `E/🛂️manifest/🦀️.rs:798`-`805`. Passed centrally per `🖌️brush-and-eraser`: `🌟️generators` only. New icons blank until an assets build |
| 7 | Brush (variable width, pen pressure) | tested (TS only) | `CP/🖌️drawing-session/🦀️.rs:541`, `S/🧬️schema/🧮️geometry/🖌️brush/`. Passed centrally per `🖌️brush-and-eraser`: `🖌️brush` kernel only |
| 8 | Eraser | tested (TS only) | `E/🛂️manifest/🦀️.rs:776` (`erasePaths`), `S/🧬️schema/🧮️geometry/🧽️eraser/`. Passed centrally per `🖌️brush-and-eraser`: `🧽️eraser` kernel only; filled-region erase is Rust only |
| 9 | Type tool (T) | written (untested) | `CP/🔤️text-edit/🦀️.rs:21`; React `R/📐️Canvas2dHost/🔤️text-overlay/`; wgpu `R/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection/🔤️canvas-text-accessibility/🦀️.rs` and `🎭️scene-state/🔤️text-field` |
| 10 | Eyedropper (I) | written (untested) | `E/🛂️manifest/🦀️.rs:806`; `C/🖌️style-transfer/🦀️.rs` |
| 11 | Hand tool (H) | partial | A Pan tool exists (`E/🛂️manifest/🦀️.rs:809` `transformMove`; `R/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:531`, wgpu `R/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs:508`). No `h` letter |
| 12 | Scissors / knife | partial | Cut at anchor and segment (`C/🎛️edit-selection/🪡️paths/🦀️.rs:13`, `S/🧬️schema/🧮️geometry/✏️editing/🦀️.rs:134`). No knife drawn across shapes |
| 13 | Lasso selection | written (untested) | `CP/🛠️canvas-tool/🦀️.rs:252` |
| 14 | Gradient tool, shape builder, blob brush, curvature, width tool, measure, slice | missing | No tool id for gradient tool, shape builder, blob brush, curvature, width, measure or slice (utility list at `E/🛂️manifest/🦀️.rs:788`-`809`). Gradient editing exists as handles (row 63) |

## 2. Selection (10 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 15 | Select all (mod+a) | written (untested) | `E/🖥️play-app/🦀️.rs:154` (`interaction_select_all`), `C/🎛️edit-selection/🎯️reach/🦀️.rs:17` |
| 16 | Deselect (Esc, mod+alt+a) | written (untested) | `E/🛂️manifest/🦀️.rs:849`-`851` (`escape`, `mod+shift+a`, `mod+alt+a`) |
| 17 | Invert selection | written (untested) | `C/🎛️edit-selection/🎯️reach/🦀️.rs:22` (`invert`); `E/🛂️manifest/🦀️.rs:357` |
| 18 | Marquee, lasso, node selection | written (untested) | `CP/🛠️canvas-tool/🦀️.rs:247`-`265` |
| 19 | Select same fill, same stroke, same type | missing | Only select by layer name (`searchLayers`, `C/🎛️edit-selection/🎚️panel/🦀️.rs:262`); no same fill, stroke or type |
| 20 | Select object behind / inside a group | written (untested) | Alt-click and Ctrl/Cmd pick (`S/🧬️schema/🧮️geometry/🪆️pick-depth/🦀️.rs:6`); "Select Here" (`E/🖱️context-menu/🦀️.rs:143`) |
| 21 | Live selection status (count, bounds) | written (untested) | `E/🧮️status/🦀️.rs:8` (layer and selection counts) |
| 22 | Lock and hide selection | written (untested) | `C/🎛️edit-selection/🦀️.rs:57`-`65`; `mod+shift+l`/`h` `E/🛂️manifest/🦀️.rs:871` |
| 23 | Selection by touch | written (untested) | Touch picks with 22 px tolerance (`CP/🎯️tool-context/🦀️.rs:164`, `E/🖐️gesture-owners/🦀️.rs:207`); add-to-selection on the touch gesture bar (`R/🎛️gesture-bar/🟦️.tsx:35`). Marquee by touch not walked |
| 24 | Undo for selection changes | missing (by design) | `☑️selection-arrangement`: no undo row for selection |

## 3. Transform (10 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 25 | Move by drag and by arrow keys | written (untested) | Nudge `E/🛂️manifest/🦀️.rs:501`, keys from `:889`; `C/🕹️nudge-selection`; small and large step selectable (`S/🧬️schema/🧮️geometry/🎚️transform-panel/🦀️.rs:23`) |
| 26 | Resize with handles, shift and alt | written (untested) | `S/🧬️schema/🧮️geometry/🎛️handles/🦀️.rs:42` (`constrained`, `centered`) |
| 27 | Rotate, 15° steps with shift | written (untested) | `S/🧬️schema/🧮️geometry/🎛️handles/🦀️.rs:49` (15° with Shift) |
| 28 | Rotate 90° | written (untested) | `C/🎛️edit-selection/🦀️.rs:47` (`ORIENTATIONS`), `🔄️orient/` |
| 29 | Flip horizontal and vertical | written (untested) | `C/🎛️edit-selection/🦀️.rs:47`; `shift+h`, `shift+v` `E/🛂️manifest/🦀️.rs:869` |
| 30 | Skew | written (untested) | `S/🧬️schema/🧮️geometry/🎛️handles/🦀️.rs:65` (`skew_motion`); written as absolute transforms, not a skew mutation |
| 31 | Numeric transform panel: X, Y, W, H, rotation, units | written (untested) | X, Y, W, H, rotation, skew with arithmetic and px/mm/pt: `E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`, `S/🧬️schema/🧮️geometry/🎚️transform-panel/🦀️.rs:5` (a0b6fe82d97355bb7) |
| 32 | Reference point for numeric transform | written (untested) | Nine reference points: `E/📌️panels/🔍️properties/🎚️transform/🦀️.rs:86`; setting kept per session only |
| 33 | Scale strokes and effects toggle | missing | No match for a scale-strokes or scale-effects toggle |
| 34 | Transform again / repeat last transform | partial | `duplicateAgain` (`mod+shift+d`, `E/📌️panels/🔍️properties/🎚️transform/🦀️.rs:106`) repeats the last move or transform on a copy only |

## 4. Paths (12 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 35 | Add, delete, convert node (smooth, corner, symmetric) | written (untested) | `S/🧬️schema/🧮️geometry/✏️editing/🦀️.rs:74` (`NodeMode`); batch modes `E/📌️panels/🔍️properties/🦀️.rs:526`; pen add/remove/convert `CP/🖊️pen-draft` |
| 36 | Join open paths | written (untested) | `C/🎛️edit-selection/🪡️paths/🦀️.rs:13`; `mod+j` |
| 37 | Compound path make and release | written (untested) | Same list (`combinePaths`, `releaseCompound`); `mod+k`, `mod+alt+shift+k` `E/🛂️manifest/🦀️.rs:874` |
| 38 | Reverse path direction | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:256` (inspector "reverse"); `S/🧬️schema/🧮️geometry/✏️editing/🦀️.rs:202` |
| 39 | Simplify path | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:438` (`simplifyPaths`), preview in `C/👻️region-preview`; `C/📉️simplify-paths` |
| 40 | Outline stroke | written (untested) | `C/✒️outline-stroke`; `E/🛂️manifest/🦀️.rs:405`, `mod+shift+o`. The TS planner pass recorded in `🪡️path-operations` predates later changes |
| 41 | Offset path | partial | `C/📏️offset-path`, preview `C/👻️preview-path-operation`. Per `🪡️path-operations` a single self-intersecting contour offsets wrongly and open paths only grow outward |
| 42 | Flatten boolean | written (untested) | `C/🫓️flatten-boolean`; `E/📌️panels/🔍️properties/🦀️.rs:507`; `mod+e` |
| 43 | Cut at anchor, cut at segment | written (untested) | `S/🧬️schema/🧮️geometry/✏️editing/🦀️.rs:53`, `:134`; `cutPath` in `C/🎛️edit-selection/🪡️paths` |
| 44 | Round corners on path vertices (live corners) | missing | Only the rectangle generator has a corner radius (`S/🧬️schema/🧮️geometry/🌟️generators/🦀️.rs:12`) |
| 45 | Average anchors, align anchors | missing | No match for average or align anchors |
| 46 | Close path with pen | written (untested) | `CP/🖊️pen-draft/🦀️.rs:108`, `:193` |

## 5. Boolean (5 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 47 | Union | written (untested) | `S/🧬️schema/🦀️.rs:281` `DRAWING_BOOLEAN_OPERATIONS`; `C/🔀️combine-boolean` |
| 48 | Difference (subtract front) | written (untested) | Same list (`difference`) |
| 49 | Intersection | written (untested) | Same list (`intersection`) |
| 50 | Exclude (xor) | written (untested) | Same list (`xor`) |
| 51 | Divide, trim, merge, crop (Pathfinder) and live boolean editing | missing | Only four operations in `S/🧬️schema/🦀️.rs:281`; operands stay live, no divide, trim, merge or crop |

## 6. Stroke (9 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 52 | Stroke width | written (untested) | Stroke width in the inspector, `E/📌️panels/🔍️properties/🦀️.rs` |
| 53 | Caps and joins | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:147` (`strokeCap`, `strokeJoin`) |
| 54 | Miter limit | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:79` |
| 55 | Dash pattern and dash offset | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:80` (dash offset); SVG import keeps it |
| 56 | Stroke alignment (centre, inside, outside) | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:81`; closed contours only |
| 57 | Arrowheads (start, end) | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:82`; open contours only; arc arrowheads not previewed while dragging |
| 58 | Stroke gradient and stroke pattern | partial | Model and renderers have `stroke.paint` (`S/🧬️schema/🦀️.rs:391`, `S/🧬️schema/🎬️scene/🎀️decoration/🦀️.rs:603`), SVG import keeps it. No inspector control or command sets a stroke gradient or pattern |
| 59 | Variable-width stroke profile | missing | No width profile in `S/🧬️schema/🖊️stroke`; only the brush varies width |
| 60 | Copy style and paste style | written (untested) | `C/📋️copy-style`, `C/🖨️paste-style`; `mod+alt+c`/`v` `E/🛂️manifest/🦀️.rs:878`; per window, not the system clipboard |

## 7. Fill (6 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 61 | Solid fill | written (untested) | Inspector fill kinds `E/📌️panels/🔍️properties/🦀️.rs:303`; `C/🎨️edit-fill` |
| 62 | Linear and radial gradient | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:303`-`333` (linear, radial, stops) |
| 63 | Gradient handles on canvas | written (untested) | `CP/🖌️drawing-session/🦀️.rs:172` (`gradient_grab`), `S/🧬️schema/🧮️geometry/🎛️handles/🌈️gradient/` |
| 64 | Fill rule (non-zero, even-odd) | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:70` (`fillRule`) |
| 65 | Pattern fill and conic fill | partial | `S/🧬️schema/🦀️.rs:345` (`ConicGradient`, `Pattern`), inspector `:307`; no pattern image picker |
| 66 | Gradient mesh | missing | No match |

## 8. Colour (12 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 67 | Hex, rgb, hsl input and parsing | partial | Picker takes hex and R, G, B fields (`F/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎨️colour-picker-model/🦀️.rs:6`, `:108`); `hsl()` only in SVG import (`…/🎨️svg/…/🎨️style/🦀️.rs:174`), no HSL input |
| 68 | Colour picker, document colours, recent colours | written (untested) | Recent colours `R/🗣️Interpreter/🎨️swatches/🟦️.tsx:40`; document colours `E/📌️panels/🔍️properties/🦀️.rs:194` |
| 69 | Swatches (document swatches) | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:194` (`swatch_row`), `S/🧬️schema/🎨️fill/🖍️swatches/` |
| 70 | Swatch library, named palettes | missing | Only document and recent swatches |
| 71 | HSB colour model | missing | No HSB input (channels are Hex, R, G, B) |
| 72 | CMYK colour model | missing | No match for cmyk |
| 73 | Lab, OKLCH, HWB | missing | No match for Lab, OKLCH or HWB as colour input |
| 74 | Colour harmony | missing | No match |
| 75 | Contrast checker (WCAG ratio) | missing | No checker for artwork colours (contrast code exists only for canvas chrome `R/📐️Canvas2dHost/🖋️ink` and the theme editor) |
| 76 | Screen eyedropper (pick from anywhere on screen) | missing | Eyedropper samples layers only (`C/🖌️style-transfer`); no `EyeDropper` use |
| 77 | Global colours (linked swatches) | missing | No match |
| 78 | Colour-blind simulation | missing | No match |

## 9. Text (12 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 79 | Text tool and on-canvas editing | written (untested) | Same as row 9; draft, commit on Escape, mod+Enter, blur or outside press. Text on a path is typed straight |
| 80 | Font family (three families) | written (untested) | `S/🧬️schema/📝️text/🔤️family/🦀️.rs:7` (Anta, Kelly Slab, Share Tech Mono, Noto Emoji, Libertinus Serif) |
| 81 | Font size | written (untested) | Inspector `E/📌️panels/🔍️properties/🦀️.rs`, `CP/🔤️text-edit` |
| 82 | Italic | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:117` (`textItalic`, Libertinus Serif only) |
| 83 | Bold / font weight | planned | `🔤️fonts-plan` (weight in typography); not built, the bold face files are not in the repo |
| 84 | Alignment, box width and wrapping, line height, letter spacing | tested (TS only) | `E/📌️panels/🔍️properties/🦀️.rs:118`. `🔤️text-editing`: TS typography passed in an earlier round; the later line-break change is not run |
| 85 | Text to outlines | tested (TS only) | `C/🎛️edit-selection/🔤️glyph-outline/`; `E/🛂️manifest/🦀️.rs:405`. TS glyph-outline passed in an earlier round (`🔤️text-editing`) |
| 86 | Text on path | written (untested) | `C/🎛️edit-selection/🧵️text-path/🦀️.rs:9`; start-offset handle `S/🧬️schema/🧮️geometry/🎛️handles/🧵️text-path/`; letters move on release |
| 87 | Font list search and font browser | planned | `🔤️fonts-plan`; `F/🔨️modules/◻️2d/📝️text/🔤️font/🗂️library/🦀️.rs:67` (`font_families`) exists, nothing in Draw calls it |
| 88 | Area text (text in shape) | missing | No match |
| 89 | OpenType features (ligatures, numerals) | missing | No match |
| 90 | Spell check | missing | No match |

## 10. Images (6 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 91 | Place image (PNG, JPEG, SVG) by paste and drop | written (untested) | `C/📥️import-image/🦀️.rs:20`, `C/📥️import-svg`; drop `R/🏛️ShellHost/🛬️natural-file-drop` |
| 92 | Reset to original size, restore proportions | written (untested) | `E/📌️panels/🔍️properties/🦀️.rs:492` (`imageReset`, `imageProportions`) |
| 93 | Crop image | written (untested) | Schema `crop`, inspector fields, canvas crop mode `CP/✂️crop-tool/🦀️.rs:22` and `E/📌️panels/🔍️properties/🦀️.rs:492`; raster rounds to whole asset pixels |
| 94 | Replace image | planned | Designed in `🗂️document-structure` (import + `update-image` + crop); no replace-image command in code. Owner ade985947885aad60 |
| 95 | Image trace (bitmap to vector) | written (untested) | `CP/🧵️trace-pointer-job`; utility `trace` |
| 96 | Image adjust (brightness, contrast) and filters | missing | No match for brightness, contrast or image filters |

## 11. Layers and groups (10 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 97 | Layer list with rename, lock, hide | written (untested) | Rename `E/📌️panels/🗂️layers/🦀️.rs:167`; lock and visible `E/📌️panels/🔍️properties/🦀️.rs:66`; `toggleLayerVisible` `E/🛂️manifest/🦀️.rs:637` |
| 98 | Stacking order (front, back, forward, backward) | written (untested) | `mod+]`/`[` `E/🛂️manifest/🦀️.rs:865`; `C/🚚️move-layer` |
| 99 | Drag to reorder in the layer tree | written (untested) | `C/🪂️drop-on-layer-tree`; multi-drag `C/🚚️move-layer/🦀️.rs:39` (`plan_many`) |
| 100 | Nested groups and group compositing | written (untested) | `mod+g`, `mod+shift+g` `E/🛂️manifest/🦀️.rs:858`; `C/🎛️edit-selection/🧩️ungroup` |
| 101 | Isolation mode (edit inside group) | written (untested) | Enter a group by double-click, Escape leaves; veil `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:502` |
| 102 | Clipping mask (make and release) | written (untested) | `E/🛂️manifest/🦀️.rs:334`, `mod+alt+g`; rendered by the scene plan and React (`R/📐️Canvas2dHost/🎨️paint/🟦️.ts:81`), wgpu by outline only |
| 103 | Duplicate layer and duplicate (mod+d) | written (untested) | `C/📋️duplicate-layer`; `mod+d`; Alt-drag |
| 104 | Layer search and filter | written (untested) | Search field `E/📌️panels/🗂️layers/🦀️.rs:215` (`searchLayers`); no filter by kind |
| 105 | Layer colour labels | missing | No match |
| 106 | Merge selected layers into one | missing | Only flatten boolean and group |

## 12. Artboards (5 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 107 | One artboard: width and height, fit artboard to drawing | written (untested) | `C/🖼️artboard/🦀️.rs:13`, `:30`; `E/📌️panels/🔍️properties/🦀️.rs:362` |
| 108 | Multiple artboards (create, move, delete) | planned | `🗂️document-structure`: design and geometry module `S/🧬️schema/🧮️geometry/🖼️artboards/` only; `S/🧬️schema/🦀️.rs:815` still holds one width and height (ad844b0f1cd5f98ae) |
| 109 | Artboard presets and names | planned | Presets exist uncalled (`S/🧬️schema/🧮️geometry/🖼️artboards/🦀️.rs:23`); artboards have no name in the schema |
| 110 | Export one artboard or all artboards | planned | `ExportOptions.artboards` agreed, absent from `S/🚪️io/📤️export/📦️owned/🦀️.rs:16` |
| 111 | Artboard background colour | planned | `S/🧬️schema/🦀️.rs:815` has width and height only; `artboards[].background` designed, not started (ad844b0f1cd5f98ae) |

## 13. Symbols and components (3 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 112 | Symbols: create, instance, edit master | planned | Geometry only: `S/🧬️schema/🧮️geometry/💠️symbols/🦀️.rs:34`; no `instance` layer kind |
| 113 | Component libraries and shared assets | missing | No match |
| 114 | Symbol override per instance | missing | No match |

## 14. Guides, grid, rulers (6 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 115 | Snap to grid, grid spacing | tested (TS only) | `C/🌐️set-snap-grid`, `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🦀️.rs:54`. Passed centrally per `🖌️brush-and-eraser`: `🧲️snapping` geometry only |
| 116 | Grid display | partial | `R/📐️Canvas2dHost/📏️guides/` (web); no grid drawing found in the wgpu canvas |
| 117 | Rulers | partial | `R/📐️Canvas2dHost/📏️guides/🟦️.ts:72` (web only), no pointer marker |
| 118 | Manual guides (drag from ruler) | planned | Geometry only `S/🧬️schema/🧮️geometry/📏️guides/🦀️.rs:18`; no guide in the schema. `🔤️fonts-plan` names guides work by ac8e761b51ea9258b |
| 119 | Smart guides while dragging | tested (TS only) | `CP/🧲️snapping/🦀️.rs:150`-`240`, `S/🧬️schema/🧮️geometry/🧲️snapping/`. Passed centrally per `🖌️brush-and-eraser`: geometry only, the guide lines on canvas not run |
| 120 | Pixel grid at high zoom | missing | No match |

## 15. Snapping (4 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 121 | Snap to objects (edges, centres, anchors) | tested (TS only) | `C/🧲️set-snap-objects`, `CP/🧲️snapping/🦀️.rs:150`. Passed centrally per `🖌️brush-and-eraser`: geometry only |
| 122 | Snap angle with shift (15°) | written (untested) | `S/🧬️schema/🧮️geometry/🎛️handles/🦀️.rs:49`; 45° for lines and new shapes `🌟️generators/🦀️.rs:46` |
| 123 | Suspend snapping with ctrl or cmd | written (untested) | `CP/🧲️snapping/🦀️.rs:240` |
| 124 | Snapping toggles in window options and palette | written (untested) | `…/🖼️canvas/☑️options/🧲️snapping`; `mod+u`, `mod+shift+u` `E/🛂️manifest/🦀️.rs:856` |

## 16. View and navigation (9 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 125 | Zoom in, zoom out, 100 % | written (untested) | `E/🛂️manifest/🦀️.rs:685`; `mod+=`, `mod+-`, `mod+0` |
| 126 | Fit drawing, fit selection | written (untested) | `C/🔭️view-window/🦀️.rs:16`; `shift+1`, `shift+2` `E/🛂️manifest/🦀️.rs:883` |
| 127 | Fit artboard | written (untested) | `E/🛂️manifest/🦀️.rs:706` (palette only) |
| 128 | Pan with space-drag and middle button | written (untested) | `R/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:531`; wgpu `R/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs:508` |
| 129 | Pinch and wheel zoom at pointer | written (untested) | `R/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:710`; wgpu pinch `…/⌨️scene-input/🦀️.rs:407` |
| 130 | Navigator (overview map) | missing | No navigator for the draw canvas |
| 131 | Canvas rotation | missing | No match |
| 132 | Outline (wireframe) view | missing | No match |
| 133 | Full screen and presentation mode | partial | Full screen toggle in the shell (`R/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx:244`); no presentation mode |

## 17. Export (10 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 134 | SVG export | written (untested) | `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/…/🧵️write/`; pattern, conic wedges, clip and filters (`🎨️effects-rendering`) |
| 135 | PNG export with scale (1, 2, 3, custom) | written (untested) | `C/📤️export-document/🧵️export/🦀️.rs:35`; `scale` argument `E/🛂️manifest/🦀️.rs:564`; effects in `S/🧬️schema/🎬️scene/📷️raster/🦀️.rs:5` |
| 136 | PDF export | partial | `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/…/🧵️write/🦀️.rs` (paints, masks, groups, hard shadow). Per `📖️pdf-export` Rust draws no blur |
| 137 | DXF and DWG export | written (untested) | `C/📤️export-document/🧵️export/🦀️.rs:38`-`39` |
| 138 | TXT and JSON export | written (untested) | `…/🧵️export/🦀️.rs:40`-`41` |
| 139 | Export selection only | tested (TS only) | `selection` argument `E/🛂️manifest/🦀️.rs:566`. `🔁️file-exchange`: TS `export-document` passed centrally; Rust not run |
| 140 | Export background option (transparent SVG and PDF) | written (untested) | `transparent` argument `E/🛂️manifest/🦀️.rs:565` (PNG, SVG, PDF); `S/🚪️io/📤️export/📦️owned/🦀️.rs:21` |
| 141 | JPEG export | missing | Formats are png, pdf, svg, dxf, dwg, txt, json (`C/📤️export-document/🧬️schema/🔣️.json`) |
| 142 | WebP, EPS, GIF export | missing | Same list |
| 143 | Export at 2x and 3x for multiple sizes in one step | missing | One scale per export |

## 18. Import (6 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 144 | SVG import (Inkscape, Illustrator, Figma files) | written (untested) | `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/…/📄️document/`; `E/🛂️manifest/🦀️.rs:289` (`importSvg`). The TS import test failed to load once; no rerun is reported |
| 145 | PNG and JPEG import | written (untested) | `C/📥️import-image/🦀️.rs:20` |
| 146 | PDF import | missing | PDF code is export only |
| 147 | Native Illustrator, Photoshop or Figma file import | missing | No match |
| 148 | Drag and drop from file system onto canvas | written (untested) | `R/🏛️ShellHost/🛬️natural-file-drop`, `R/🛠️ShellHelpers/📍️surface-point/🟦️.ts:15`; drop position not tested in a browser |
| 149 | Import font files | planned | `🔤️fonts-plan` phase B; identity and admission `F/🔨️modules/◻️2d/📝️text/🔤️font/{🪪️identity,🗂️library}` uncalled |

## 19. Clipboard (6 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 150 | Copy, cut, paste (framework shortcuts) | written (untested) | `E/📋️clipboard`; `E/🖱️context-menu/🦀️.rs`; framework shortcuts |
| 151 | Paste in place (mod+shift+v) | written (untested) | `E/🛂️manifest/🦀️.rs:877` (`mod+shift+v`) |
| 152 | Paste SVG text as layers | written (untested) | `E/📋️clipboard/🧵️job/🎨️svg/🦀️.rs:12`; limit 1024 layers, 32 levels |
| 153 | Paste PNG from system clipboard | written (untested) | `R/🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts:34`, `:81`, `:93` (pasted images go to `importImage`) |
| 154 | Copy as SVG or PNG to system clipboard | written (untested) | "Copy as SVG" / "Copy as PNG" `E/🖱️context-menu/🦀️.rs:120`, `C/📤️export-document/🧵️export/🦀️.rs:290` (`ClipboardWrite`), host `R/🏛️ShellHost/⚡️host-effects/🟦️.ts:119`. Owner ade985947885aad60 |
| 155 | Paste in front and paste behind | written (untested) | `E/🖱️context-menu/🦀️.rs:116`; `E/📋️clipboard/🦀️.rs:26`. Owner ade985947885aad60 |

## 20. History (4 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 156 | Undo and redo (mod+z, mod+shift+z) | written (untested) | `E/🛂️manifest/🦀️.rs:847`-`848` |
| 157 | One undo step per gesture and per command | written (untested) | One transaction per gesture and command (`CP/🖌️drawing-session`, `C/🎛️edit-selection`); not asserted by any run |
| 158 | History panel (list of steps) | written (untested) | Framework history panel injected into every app (`F/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/🦀️.rs:340`, `R/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx:167`) |
| 159 | Undo across windows | written (untested) | One history per document, undo stacks keyed by actor (`F/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel`) |

## 21. Keyboard shortcuts and help (5 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 160 | Key bindings declared per action | written (untested) | `E/🛂️manifest/🦀️.rs:847`-`904` |
| 161 | Tool letters (V A N P B R O L I T) | written (untested) | `E/🛂️manifest/🦀️.rs:788`-`806` (v a n p b k e t r o l i) |
| 162 | No chord shared by two actions | written (untested) | `🧵️integration-review-dec22`; collision law in `E/🧪️tests/🔬️unit/🧰️utility-laws` and `✏️s/🧪️tests/⌨️app-shortcuts`, not run |
| 163 | Shortcut reference or cheat sheet, searchable | written (untested) | Settings ▸ Keybindings with search, opened with `?` (`F/🔨️modules/🛂️manifest/⌨️shortcuts/`, `R/📌️ChromePanels/⌨️settings-keybindings/`). Gesture modifiers not listed yet |
| 164 | Customise shortcuts | written (untested) | Capture, override and reset `R/📌️ChromePanels/⌨️settings-keybindings/🟦️.tsx:46` |

## 22. Command palette and menus (3 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 165 | Command palette with every action | written (untested) | Manifest commands `E/🛂️manifest/🦀️.rs`; `E/🗣️terminology/🦀️.rs`; a few internal commands are not in the palette |
| 166 | Right-click context menu | written (untested) | `E/🖱️context-menu/🦀️.rs`; `R/📐️Canvas2dHost/🟠️context-menu/` |
| 167 | Menu bar with grouped menus | written (untested) | `F/🔨️modules/🛂️manifest/🍔️menu-bar/`, `R/🍔️MenuBar/🟦️.tsx`, wgpu `R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/…/🍔️menu-bar/` (a486a0e0338ae2210) |

## 23. Accessibility (7 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 168 | EN and DE labels on actions and controls | written (untested) | `E/🗣️terminology/🦀️.rs`; refusals EN/DE in `S/🧬️schema/📢️fault-notices/🦀️.rs` |
| 169 | No default language (rule of the repo) | written (untested) | No default-locale fallback found by grep; refusals are localized codes (`S/🧬️schema/📢️fault-notices`). Not proven by a run |
| 170 | Keyboard-only drawing (utility chords) | written (untested) | Keyboard cursor `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:312`, `R/📐️Canvas2dHost/🎯️keyboard-cursor/`; Enter places shapes. Eyedropper, trace and boolean flows not walked. Owner a7f4468a8c5650ddb |
| 171 | Screen reader names (ARIA, roles) | written (untested) | Canvas outline `…/🖼️canvas/🌳️outline/🦀️.rs`, `R/📐️Canvas2dHost/🌳️outline/🟦️.tsx:114` (listbox), `R/📢️announce/🟦️.ts:5`. Owner a7f4468a8c5650ddb |
| 172 | Visible focus and logical focus order on canvas | partial | React outline has a focus ring; wgpu outline rows have no own focus ring or label. Canvas focus order not verified. Owner a7f4468a8c5650ddb |
| 173 | Font size and UI scaling | missing | No UI scale or font size setting found in `R/📌️ChromePanels` |
| 174 | High-contrast theme and reduced motion | partial | Forced colours on the React canvas (`R/📐️Canvas2dHost/🌓️forced-colors/`), CSS `forced-colors` and `prefers-reduced-motion` (`F/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css:6748`, `:1446`). No in-app switch; wgpu does not detect forced colours |

## 24. Preferences and customisation (5 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 175 | Per-window local settings (grid, rulers, camera) | written (untested) | `…/🖼️canvas/🎚️config/🦀️.rs:15`-`22` |
| 176 | Tool options persisted | written (untested) | `C/🎚️set-tool-option`, `C/📌️set-keep-tool-active`; `E/🛂️manifest/🦀️.rs:774` |
| 177 | Units preference for UI (mm, px, pt) | partial | px/mm/pt in the transform panel only (`S/🧬️schema/🧮️geometry/🎚️transform-panel/🦀️.rs:5`), per session; no persisted unit preference |
| 178 | Preferences screen | written (untested) | `R/📌️ChromePanels/⚙️settings-general/🟦️.tsx`; wgpu `R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/` |
| 179 | Theme (light, dark) | written (untested) | `R/📌️ChromePanels/⚙️settings-general/🟦️.tsx:129`-`131`; theme editor `🎨️settings-theme/` |

## 25. Collaboration (5 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 180 | Multi-user event log and shared document | written (untested) | Events and shared document; concurrent edits under a running gesture handled (`CP/🖌️drawing-session/🦀️.rs:669`, `:864`). No two-editor run exists |
| 181 | Presence (who is here) | written (untested) | `E/👥️presence/🦀️.rs:16`; peer overlays `R/👕️canvas-presence/`, `R/📐️Canvas2dHost/🟦️.tsx:92` |
| 182 | Remote cursors and selections | written (untested) | Peer selection box and gesture outline `…/🖼️canvas/🦀️.rs:173`; cursors `R/👕️canvas-presence/🟦️.tsx:80`. A node drag shares nothing |
| 183 | Comments on a drawing | missing | No comment code in the draw plugin or the collaboration layer |
| 184 | Version history view and restore | written (untested) | History panel with Restore (`F/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/🦀️.rs:369`); not verified for draw |

## 26. Reliability (7 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 185 | Autosave of local work | partial | The shell attaches an autosave folder where the host has a data folder (`R/🏛️ShellHost/📎️local-folders/🟦️.tsx:95`, `:116`, `R/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts:350`). Nothing for a host without one |
| 186 | Crash recovery after restart | partial | A reload or restart reattaches the remembered folder (`…/📎️local-folders/🟦️.tsx:90`); no recovery prompt, uncommitted gestures are lost, never walked |
| 187 | Error messages with reasons (localized) | written (untested) | `S/🧬️schema/📢️fault-notices/🦀️.rs` (EN/DE); internal errors reach people only as a generic notice |
| 188 | Limits refused with a message (PNG size, layers) | written (untested) | PNG size `S/🧬️schema/📢️fault-notices/🦀️.rs:141`; layer limit `S/🧬️schema/🎬️scene/🧵️mounted/🚧️excess/🦀️.rs` |
| 189 | Progress and cancel for long jobs | written (untested) | Resumable jobs with cancel (`C/🎛️edit-selection/🧵️region-job`, `C/📤️export-document/🧵️export`, import jobs) |
| 190 | Large drawings above 1,024 layers | partial | Above 1024 layers the canvas only says why (`S/🧬️schema/🎬️scene/🧵️mounted/🚧️excess/🦀️.rs:10`); paged nodes, tiles and id index are test-only (`S/🧬️schema/🎬️scene/🦀️.rs:31`) |
| 191 | Speed at 10,000 and 50,000 layers | partial | Incremental canvas and culling written (`…/🖼️canvas/🦀️.rs:612` manifest surface), benches written; nothing measured, wgpu ignores the manifest |

## 27. Touch and pen (4 rows)

| # | Feature | State | Evidence |
|---|---|---|---|
| 192 | Pen pressure | written (untested) | `CP/🦀️.rs:218`, `C/↔️canvas-pointer-move/🦀️.rs:73`, `R/📐️Canvas2dHost/👆️pointer-lane/`; brush width also follows sample spacing |
| 193 | Pinch zoom on touch | written (untested) | `R/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:698` |
| 194 | Finish and cancel a pen path by touch | written (untested) | Touch gesture bar: cancel, next, done (`R/🎛️gesture-bar/🟦️.tsx:9`, mounted `R/📐️Canvas2dHost/🟦️.tsx:81`) |
| 195 | Multi-touch rotate, touch-sized handles | partial | Touch widens picking (`CP/🎯️tool-context/🦀️.rs:164`), two fingers pan and zoom; no multi-touch rotate |

## Missing features: priority and where they belong

Rows written since the first audit (autosave where the host has a data folder, shortcut overview and customising, numeric transform, screen reader names, presence, layer search, align to key object, version history) are dropped from this table.

| Priority | Feature (row) | Where it would belong |
|---|---|---|
| must | Autosave without a host data folder (185) | Host persistence layer, framework owned |
| must | Crash recovery flow (186) | Same persistence layer, with a prompt after an unclean stop |
| must | Canvas for more than 1,024 layers (190, 191) | Scene pipeline caps and canvas transport (`🏔️large-drawings`) |
| should | Comments on a drawing (183) | Framework collaboration layer with an event kind; draw shows it |
| should | Pathfinder divide, trim, merge (51) | `C/🔀️combine-boolean` with new operations in `DRAWING_BOOLEAN_OPERATIONS` (`S/🧬️schema/🦀️.rs:281`) |
| should | Round corners on path vertices (44) | `C/✏️edit-path` as a new path edit kind |
| should | Bold and own fonts (83, 87, 149), planned | `🔤️fonts-plan`; needs the bold face files |
| should | Stroke gradient and pattern control (58) | `E/📌️panels/🔍️properties/`, the model already carries `stroke.paint` |
| should | Replace image (94), planned | `E/🎮️commands/`, owner ade985947885aad60 |
| should | HSL, HSB and CMYK input (67, 71, 72) | Colour picker model (`F/🔨️modules/🖱️ui/…/🎨️colour-picker-model`) |
| should | Swatch library and named palettes (70) | Document swatches extended to a library |
| should | Import PDF (146) | `C/` import sibling with a PDF reader |
| should | Export JPEG (141) | `C/📤️export-document` next to PNG |
| should | Persisted units preference (177) | Local preferences, used by the transform panel |
| should | Font size and UI scaling (173) | Shell UI |
| should | High-contrast switch, forced colours on wgpu (174) | Shell UI, theme tokens |
| should | Tooltips on controls, partly written | The utility rail sets titles (`R/🎛️UtilityTree/🟦️.tsx:238`); other controls not checked |
| could | Gradient tool, shape builder, blob brush, measure, knife, `h` for Pan (11, 12, 14) | New tool commands and `E/🛂️manifest/🦀️.rs` utilities |
| could | Select same fill or stroke (19) | `C/🎛️edit-selection/🎯️reach/` |
| could | Navigator, canvas rotation, outline view, pixel grid, presentation mode (120, 130-133) | `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/` view options and shell |
| could | Contrast checker, colour harmony, screen eyedropper (74-76) | Colour panel |
| could | Gradient mesh (66) | Fill schema |
| could | Variable-width stroke profile (59) | Stroke schema, after the brush kernel |
| could | Image adjust and filters (96) | Compositing effects schema |
| could | Area text, OpenType features, spell check (88-90) | Text layout |
| could | Layer colour labels, merge layers (105, 106) | Layer schema, `C/🧵️patch-layers` |
| could | Symbol overrides, component libraries (113, 114) | After the planned symbols pass (112) |
| could | Export WebP, EPS, GIF, several scales at once (142, 143) | `C/📤️export-document` |
| could | Multi-touch rotate (195) | Pointer handling in `CP` |

## What stayed unclear

- Nothing is compiled. The tree was edited by many agents at once and `🧵️integration-review-dec22` records one lost edit, so "written" can still fail to build.
- Claims in reports that the code did not bear out or that are stale:
  - `🎚️transform-and-layers` says the gesture-keys module does not exist; `R/🏛️ShellHost/⌨️gesture-keys/🟦️.ts` is there now. Its dispatch of Tab was not checked.
  - `♿️accessibility` names `✏️editor/📢️fault-notices`; the table is at `S/🧬️schema/📢️fault-notices`.
  - `🎨️effects-rendering` leaves wgpu shadow and blur to aaedbb7a1f696e8a1; no blur or shadow code was found in the wgpu canvas. No numbered row covers layer blur and drop shadow: model, inspector (`E/📌️panels/🔍️properties/🦀️.rs:103`), React canvas, SVG, PNG and PDF are written (Rust PDF without blur), live preview and wgpu are missing.
  - `🖊️appearance` and the first version of this audit cited gradient paint on strokes as usable; no control sets it (row 58).
- Still open: canvas focus order (172); keyboard walk of eyedropper, trace and boolean tools (170); whether tree-row Tab, F2 and IME behave on native; touch marquee (23); anything only a run can show, above all two users on one drawing (180-182) and autosave and restart (185, 186).

Nothing above counts as working. Every "written" row still needs a compile and a passing test.

## Decided follow-ups

- Kind of generated paths (coordinator, 2026-12-22): a star, spiral, rounded rectangle, arc, regular polygon or brush stroke is stored as a path and, while unnamed, reads "Path". The kind follows with the artboards rewrite as a persisted field; no guessing from geometry until then.
