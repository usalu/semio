# 🧾️ Aquarell modelling report

S = `🎓️teaching/🏛️architecture/🧍️staffage`. Style id `aquarell`: wet watercolour on cold-press paper.

## Deliverables

| File | Content |
|---|---|
| `S/🗂️catalog/🎭️styles/aquarell/🔣️.json` | style document (palette, pens, hatches, paint) |
| `S/🗂️catalog/👤️humans/standing-adult/🎭️styles/aquarell/🔣️.json` | 37 / 41 / 24 shapes (elevation / front / plan) |
| `S/🗂️catalog/🌳️vegetation/apple-tree/🎭️styles/aquarell/🔣️.json` | 77 / 67 / 59 |
| `S/🗂️catalog/🐕️animals/domestic-cat/🎭️styles/aquarell/🔣️.json` | 78 / 58 / 59 |
| `S/🗂️catalog/🛋️furniture/cafe-chair/🎭️styles/aquarell/🔣️.json` | 10 / 16 / 13 |
| `S/🗂️catalog/🚜️vehicles/city-car/🎭️styles/aquarell/🔣️.json` | 35 / 19 / 19 |
| `S/🗂️catalog/🪑️objects/street-lamp/🎭️styles/aquarell/🔣️.json` | 16 / 13 / 15 |

All at 1:50, `validRange` 20–75, decisions and provenance in English and German.

## How it was drawn

Every coordinate is placed by hand in the sheets `🧰️aquarell-art-<asset>.py` (one per asset, plus `🧰️aquarell-art-style.py`). The drawing board
`🧰️aquarell-author.py` only does what a board does: it lays a Catmull-Rom spline through the placed points, carries side-elevation strokes
into the frame of their bone and writes the JSON. Nothing is copied or transformed from the realistic shapes; the realistic assets were read
only for extents, bone frames and pivots (`🧰️aquarell-inspect.py`, `🧰️aquarell-frames.ts`).

To redraw: `repo ./🧰️aquarell-frames.ts 🗑️generated/aq-frames.json && python3 🧰️aquarell-author.py [style|<asset>…]`
(`sh 🧰️aquarell-build.sh <category/slug> [pose]` does it with a quick preview; `sh 🧰️aquarell-real.sh <slug> [pose] [view] [viewpoint]` renders with the real pipeline).

## The rules of the style (one hand for all six)

1. **First wash inside the pencil.** A form is one closed shape of role `body`: a pale tint (`*-pale`) or bare `paper`, outlined by the
   broken graphite of the style.
2. **Second washes without a line.** Stronger pigment is laid loosely over the first wash on the shadow side (light from the upper left,
   45°): role `texture`, which the style outlines neither in the solid nor in the line views (`paint.outline.roles` and `lineRoles` are
   both `["body", "detail"]`; no pen override anywhere). They stay a little inside the pencil contour, so a sliver of the first wash or of
   bare paper stays as the light. Washes of one bone glaze over each other (per-bone knock-out), so the deepest shadow is a cool
   `ultramarine-pale` glaze over the local colour; forms of other bones behind are hidden.
3. **Bare paper is the white.** Car windows, the lit side of the lamp column, hubs, sneakers, the cat's bib, muzzle and socks are reserved
   paper (holes in the wash by the even-odd rule, or `paper` shapes).
4. **Sparse graphite.** Open `detail` strokes only where a sketch needs them (door lines, bark, whiskers, pocket, knee folds). The line
   views are the pencil underdrawing alone: contours of the first washes and the detail strokes. The cat, whose bodies carry no line,
   has its whole contour as hand-placed strokes (back, belly, tail, legs, neck).
5. **An ultramarine stroke on the ground** under every object (role `ground`, outside the envelope; the chair has only the plan puddle, see below): a horizontal brush stroke in the
   elevations, a puddle to the lower right in plan.
6. **Wobble.** No ruled line: straight members bow by 5–20 mm, circles are freehand rings, foliage is scalloped.
7. **Soft bodies on the bones.** Human and cat are `loft` shapes in the frame of each bone (one definition for the three views), so
   poses and clips keep the anatomy; the board rounds both ends like a loaded brush tip and lays the stroke spline through the placed sections.

## Style document

- Envelope tolerance 0.08. Pens 1:50: body 0.2, detail 0.13, texture 0.1, glazing 0.1, ground 0.13 mm.
- Paint: `wash` (4 layers, opacity 0.24, offset 0.28 mm, edge darken 0.35), outline `pencil` (factor 0.8, round, roles `body` and `detail`), light azimuth 135°. Jitter is capped by the renderer at 4 % of the minor extent of a shape (default `relativeJitter`). Every swatch is `treated: true`.
- Hatches: `granulation` (stipple, used on the concrete plinth), `graphite-shade` (lines, reserved).
- Palette, 16 swatches, all `treated: true`. Light variants are transparent pigments on cream paper; dark variants are gouache on
  toned dark paper (`#24211d`), chosen so that the first wash stays lighter than the second wash and the lit side stays lighter than
  the shadow side:

| Swatch | light | dark |
|---|---|---|
| `paper` (reserved light; white gouache in dark) | #f7f3e8 | #d6cfbf |
| `graphite` | #7a756d | #aaa498 |
| `shadow-blue` (ground strokes, coolest glaze) | #b3c0e0 | #2c3760 |
| `ultramarine` / `-pale` | #3f5aa6 / #b3c0e0 | #4a63b0 / #93a5d8 |
| `burnt-sienna` / `-pale` | #a5532b / #e3b99c | #a85a34 / #d9a685 |
| `sap-green` / `-pale` | #5f8233 / #bccf93 | #5c7d33 / #a9c07a |
| `yellow-ochre` / `-pale` | #c7973a / #edddaa | #b98c34 / #e0cc8e |
| `alizarin` / `-pale` | #a8323f / #e6abad | #a03744 / #d99096 |
| `neutral-tint` / `-pale` | #5d5a66 / #c9c7ce | #6a6775 / #b5b2bd |
| `sepia` | #3d3431 | #5a4e49 |

## Per asset

| Asset | Reading |
|---|---|
| standing-adult | yellow-ochre hoodie, ultramarine jeans, pale burnt-sienna skin, sepia hair, paper sneakers; 2 soft bodies per limb segment (first wash with pencil, spindle-shaped second wash); face of two dots, nose and mouth line. Ground strokes ride on the toes. |
| apple-tree | seven scalloped sap-green clouds (one per foliage bone), hand-placed brush marks in three steps (pale, deep sap green, ultramarine glaze) on the lower right, ochre sun marks on the upper left, a dozen alizarin apples per view; burnt-sienna trunk and limbs below the crown. |
| domestic-cat | ginger tabby of outline-free ochre bodies, burnt-sienna belly shadow, five stripes and three tail rings, far legs in burnt sienna, paper bib and socks; graphite for back, belly, brow, ear, haunch, hock, whiskers. Ground puddles ride on the paws. |
| cafe-chair | pale burnt-sienna boards with a full sienna second wash and a cool glaze in the corner; each painted steel tube one ultramarine brush line (0.5 mm on paper, so no second wash). |
| city-car | alizarin body, pale on roof and shoulder, full alizarin below the belt, cool ultramarine glaze under the sill, paper light on roof and bonnet in plan; windows reserved as paper with two ultramarine reflections; tailgate and bonnet on their hinges, spokes turn with the wheels. |
| street-lamp | pale ultramarine column glazed with neutral tint and a pooled sepia core on the shadow side, granulating plinth, ochre lens with a pale ochre halo under the lantern. |

## Validation

- `validateStyle` + `validateRendition` (`S/🔨️modules/🗂️catalog/🎭️styles`): **0 issues** for all six (run inside `🧰️aquarell-render.ts`).
- JSON Schema (`S/🧬️schema/🎭️style/🔣️.json`, ajv, `🧰️aquarell-schema.ts`): style document and six renditions **valid**.
- Envelope (default pose, styled vs realistic box, metres):

| Asset | elevation | front | plan |
|---|---|---|---|
| standing-adult | 0.303 × 1.716 (0.314 × 1.716) | 0.490 × 1.716 (0.497 × 1.720) | 0.303 × 0.490 (0.314 × 0.497) |
| apple-tree | 6.85 × 6.39 (6.82 × 6.40) | 6.16 × 6.39 (6.17 × 6.39) | 6.85 × 6.08 (6.82 × 6.17) |
| domestic-cat | 0.768 × 0.356 (0.760 × 0.354) | 0.126 × 0.356 (0.126 × 0.354) | 0.752 × 0.126 (0.760 × 0.126) |
| cafe-chair | 0.488 × 0.882 (same) | 0.446 × 0.882 (0.445 × 0.882) | 0.488 × 0.446 (0.487 × 0.445) |
| city-car | 3.932 × 1.501 (3.929 × 1.500) | 1.907 × 1.506 (1.900 × 1.500) | 3.927 × 1.906 (3.929 × 1.900) |
| street-lamp | 1.478 × 6.010 (1.475 × 6.000) | 0.512 × 6.011 (0.500 × 6.000) | 1.478 × 0.507 (1.475 × 0.500) |

  Largest edge deviation about 3 % (figure depth, lamp front width); tolerance 8 %.
- Real pipeline renders (`evaluate` + `depict` + `writeSvg`, rasterised with Quick Look because `rsvg-convert` is not installed) looked at
  for all six in light-solid, plus light-line, dark-solid and non-default poses: standing-adult `pointing` and `arms-crossed`, domestic-cat
  `sitting-tail-wrapped` and `walk-phase-2`. Shapes follow their bones in all three views.
- Renders left for review in `🗑️generated/aquarell/*.svg(.png)` (delete with the ticket's generated folder).

## Follow-ups

- Round 2: `penMm: 0.01` removed from all files; no-line washes are role `texture` (and `ground`), switched off by `paint.outline.roles`.
- Round 3 (per-bone knock-out, `lineRoles`, `treated`):
  - Style: `lineRoles: ["body", "detail"]`, `treated: true` on all 15 swatches (now written by `🧰️aquarell-art-style.py`).
  - Layered glazing restored: cool ultramarine glazes again under the car sill, in the chair's corners, in the tree's deepest marks and on
    its root. Car roof and bonnet in plan stay body colour with a paper light (reads right with and without knock-out).
  - Cat: 28 more graphite strokes (tail, legs, neck, rump) so the line views show a whole cat.
  - Chair: ground strokes removed from the two elevations. Every chair bone hangs on the root that tips in `tilted-on-two-legs`, so the
    stroke tipped into the air; the plan puddle stays.
  - Inspected with the real pipeline (`🧰️aquarell-render.ts`, sheets in `🗑️generated/aquarell/`): all six assets in light-solid,
    light-line and dark-solid, plus standing-adult `arms-crossed`, `pointing`, `hands-warming`, domestic-cat `sitting-tail-wrapped`,
    `walk-phase-2`, `play-bow`, city-car `hatch-open`, cafe-chair `tilted-on-two-legs`. Validator: 0 issues everywhere; ajv: 7 files valid.
  - `🧰️render-approval.ts --style aquarell` run for the shared contact sheet (`🗑️generated/approval/aquarell/`).

- Round 4:
  - Dark variants re-chosen (table above); new swatch `shadow-blue` for ground strokes and the coolest glaze, so cast shadows are
    darker than the paper in dark mode and pale ultramarine stays a light (glass, denim, lamp column).
  - City car: tailgate frame round its glass in front and plan on the hatch bone (visible in `hatch-open`, hidden behind the body at rest in front).
  - Street lamp and café chair recoloured after the art-director note (see per-asset table); lamp got a glow halo.
  - Line views re-checked after `lineRoles` became a drawing filter: unlined washes no longer hide contours, hatches or the ground line.
  - Inspected: lamp and chair in light-solid and dark-solid; tree, figure, cat in dark-solid; tree, lamp, cat in light-line; car
    `hatch-open` in dark-solid. Re-rendered with 0 issues but not looked at again: the other light-solid and light-line sheets and the
    poses. Shared sheet re-rendered with `🧰️render-approval.ts --style aquarell` (run with the provisioned bun; `repo tools exec` stalled).

## Remaining issues

- **Chair has no ground stroke in the elevations**: every chair bone hangs on the root that tips; a non-tipping ground bone in the rig would allow one.
- **Car `hatch-open` side view**: the tailgate is still a thin band there (it is seen edge-on), with no dark boot opening behind it.
- **Line view of the cat** is a hand-placed contour, sparser than the solid view; in strongly folded poses the strokes of neighbouring bones do not meet exactly.
- Tree foliage in poses: clouds and marks are flat shapes on the foliage bones, drawn at rest; the default pose differs by less than 0.6°.
- 3D (`volumes`) is not part of this approval set.
