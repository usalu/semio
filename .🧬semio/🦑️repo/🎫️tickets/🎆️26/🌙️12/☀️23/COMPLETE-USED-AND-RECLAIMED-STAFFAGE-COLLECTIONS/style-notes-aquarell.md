# 🎨️ Aquarell style notes: used and reclaimed completion

Read this instead of the canon. `K` = this ticket, `T2` = `…/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES`, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`.
Aquarell = wet watercolour on cold-press paper: a pale first wash inside a broken pencil contour, a stronger second touch on the shadow side without a line, bare paper as the light, contours that sway, an ultramarine stroke on the ground. Light from the upper left, 45°.

## 0. Quality bar (read first)

Only three published sheets meet the bar: `T2/🧰️aquarell/cafe-chair.py`, `street-lamp.py`, `city-car.py` (drawn directly on `board.py`). Look at their sheets (`python3 K/🧰️aquarell/review.py cafe-chair --no-checks`).
Almost every published used/reclaimed sibling (kit sheets `from garden import draw`, e.g. `used-washing-machine`, `reclaimed-parquet-crate`, `reclaimed-roof-tile-pallet`, `used-slide-tower`, `used-trumpet`) fails it and must NOT be imitated in look:
- the same list of outlined parts at every scale (33/31/29/28 shapes), so at 1:200 and 1:500 the pencil clogs into a grey grid;
- every part a ruled box (`cloud` of two rings with exponent 16), no second wash at all (role `texture` count 0), no pencil details, flat fills.
Use those siblings only for the part inventory, bone names and materials of their family. Your asset must show: washes with a stronger second touch on the shadow side, hand-swayed contours, and the scale ladder of section 2.

**Rulings from the first review (binding).** Model for the look of all new assets: `K/🧰️aquarell/reclaimed-washbasin.py` beside the three canon sheets.
- 1:500 drawing: only the one main mass per view carries the pencil (`role="body"`); every other wash is `role="texture"` without a line. The pencil there is as heavy as a wash, and a ring round each part makes grey boxes.
- 3D at every scale, 1:500 included, shows the second touch as its own visible body in the second swatch on the shadow side. Open the axonometrics: a body that reads as one grey tone fails, whatever the numbers say.
- Second-touch solids keep role `texture`, details `detail`, at every scale. The axonometrics of `review.py` are the real product drawing, with the 0.1 mm outline of the style.
- A second-touch body lies on the form as a soft lens or curved shell that follows it, never as a flat slab stuck on.
- On a flat face (plate, door, panel, footing, board) the 3D second touch is NOT an ellipse in the middle: a dark `blob` there reads as a porthole. Model it with `cut` from the outline of the 2D glaze (hand-swayed, hugging the lower right edge), a few mm proud. `blob` is for round forms only. If the full pigment stands too hard against the pale (`ultramarine` on `ultramarine-pale`), make the touch narrower, not larger.
- Repeats that ARE the object (pickets, bars, plates) may exceed the shape budget if they are line-less brush strokes, fewer and wider at every coarser scale; model: `used-picket-playground-fence.py`.
- Glass: most of the pane stays pale (`paper`, or one `ultramarine-pale` wash on dark glass). The deep reflection is one slim, curved brush stroke (about a tenth of the pane, points through the spline, tapering at both ends), never a straight-edged polygon and never a third of the pane. The same holds for every second touch: `curve=False` is for members, not for shades. Things behind a pane are not painted over it when a pose or clip takes the pane away from them. Model: `reclaimed-roof-window.py`.
- Dark objects (cases, cast iron, tyres, dark plastics) are still watercolour: the first wash is `neutral-tint-pale`, the `neutral-tint` second wash covers the shadow half only with a soft swayed edge and leaves the upper left pale; `sepia` is a small pooled core, never a big wedge. A face filled edge to edge with `neutral-tint` reads as a flat technical fill.
- Vary the second touch: the same fin in the lower right corner on every form and scale looks stamped. On heaps, piles and cushions it follows the mound (an arc round the lower right, plus one touch at the crown).
- Foliage in 3D: three or more ellipsoids per plant, overlapping by a third, tilted and of different size, with the deep-green touch between them (canon: `apple-tree.py`); never single balls side by side or stacked like beads.
- Straight members with few points need `K` at every corner: without it the spline bulges beyond the points, short bars turn into capsules and the silhouette runs over 5 % although every coordinate is right. The first thing to check when a deviation has no visible cause.
- Round things are round: rims, bells, tubs, tanks and tyres go through the spline or get enough loft sections; a polygon with visible corners fails at 1:50 and 1:100. An object turned over in a pose shows its other side (the engine sorts by posed depth), but washes are translucent: give the covering face an opaque `paper` underlay.
- The silhouette percentage compares box edges only. Compare the shape itself with the realistic drawing by eye, and do not rely on the report's words alone.

> Coordinator ruling: this material table is binding for all 75 assets, so that they share one palette.

## 1. Palette by material (registry `S/🗂️catalog/🎭️styles/aquarell/🔣️.json`, closed; ids are exact)

Swatches (light hex): `paper` #f7f3e8 · `graphite` #7a756d · `shadow-blue` #b3c0e0 · `ultramarine` #3f5aa6 / `ultramarine-pale` #b3c0e0 · `burnt-sienna` #a5532b / `-pale` #e3b99c · `sap-green` #5f8233 / `-pale` #bccf93 · `yellow-ochre` #c7973a / `-pale` #edddaa · `alizarin` #a8323f / `-pale` #e6abad · `neutral-tint` #5d5a66 / `-pale` #c9c7ce · `sepia` #3d3431.
Paint (registry, not per asset): wash of 4 layers, opacity 0.24, offset 0.28 mm, edge darkened 0.35 (the pooled edge comes for free on every filled shape); outline `pencil` on roles `body` and `detail` only; hatches `granulation` (stipple, mineral first washes at 1:50 and 1:100 only) and `graphite-shade`. 3D look: lit, roughness 0.95, metallic 0, outline 0.1 mm. The same swatch is used in 2D and 3D for the same part; a swatch never changes between scales.

| Material | First wash (`body`) | Second touch (`texture`) | Third step / accent (1:50, one at 1:100) |
|---|---|---|---|
| old timber (oak, larch, softwood) | `burnt-sienna-pale` | `burnt-sienna` | `sepia` core in checks and end grain |
| new / replaced timber, pallet softwood | `yellow-ochre-pale` | `yellow-ochre` | pencil grain stroke |
| greyed weathered timber | `neutral-tint-pale` | `burnt-sienna-pale` warm remnant low, then `neutral-tint` | `sap-green` moss touch |
| rusty steel, wrought iron | `burnt-sienna-pale` | `burnt-sienna` bloom | `sepia` pit; `shadow-blue` where bare metal shows |
| painted steel (take the hue of the paint) | the `*-pale` of the hue (`sap-green-pale`, `alizarin-pale`, `ultramarine-pale`) | the full hue | `burnt-sienna` rust bloom at chips, `paper` scratch |
| light grey or white painted sheet metal (cabinets, units) | `paper` | `neutral-tint-pale` over the shadow half, swayed edge | `neutral-tint` narrow in the lower right, `shadow-blue` strip |
| galvanised / zinc | `ultramarine-pale` | `neutral-tint` | `paper` white-rust patch, `burnt-sienna` run at cut ends |
| stainless | `paper` with a `shadow-blue` reflection band | `neutral-tint-pale` | `ultramarine` scratch stroke |
| aluminium | `neutral-tint-pale` | `shadow-blue` | `paper` edge light |
| chrome-plated brass, dulled (taps, traps, wastes) | `neutral-tint-pale` | `neutral-tint` | `paper` highlight along the tube, `yellow-ochre` where the plating is worn through to the brass |
| brass, clear lacquer | `yellow-ochre-pale` | `yellow-ochre` | `paper` highlight reserved along the tube |
| brass, worn / tarnished | `yellow-ochre` | `burnt-sienna` | `sap-green` verdigris dot, `sepia` in dents |
| copper | `burnt-sienna-pale` | `burnt-sienna` | `sap-green-pale` patina at joints |
| cast iron | `neutral-tint-pale` | `neutral-tint` | `sepia` core, `burnt-sienna` rust film low |
| enamel / ceramic / vitreous china | `paper` (reserved) | `shadow-blue` on the turn-away | `neutral-tint` chip, `burnt-sienna` rust ring at the chip |
| glass | `paper` hole in the frame wash | one `ultramarine-pale` reflection | one `ultramarine` deep reflection (1:50) |
| stone (sandstone, travertine) | `yellow-ochre-pale` + `granulation` | `yellow-ochre` or `neutral-tint-pale` soiling | `neutral-tint` in joints |
| granite, concrete | `neutral-tint-pale` + `granulation` | `neutral-tint` | `shadow-blue` cool corner |
| slate | `neutral-tint` | `sepia` | `shadow-blue` sheen stroke on the lit edge |
| plastics light | `paper` or `neutral-tint-pale` | `shadow-blue` | yellowing: `yellow-ochre-pale` |
| plastics dark | `neutral-tint` | `sepia` | `paper` scuff |
| rubber (tyres, pads) | `neutral-tint` | `sepia` low | `paper` hub / wear light |
| textile, leather | pale of its hue (`alizarin-pale`, `ultramarine-pale`, `yellow-ochre-pale`) | full hue in the fold | pencil seam |
| plants / soil | `sap-green-pale` / `burnt-sienna-pale` | `sap-green` / `sepia` | `ultramarine-pale` glaze deepest |
| soot, scorch, dark openings | none (laid on the carrier) | `neutral-tint` | `sepia` core |
| PET / textile straps | `sap-green` or the hue of the strap, one brush line | none | |
| mature compost, humus | `burnt-sienna` | `sepia` | |
| ground | `shadow-blue`, role `ground` | | |

Touching parts of one swatch do not separate in 3D: give one of them the second-touch swatch or a `shadow-blue` body between.
Washes are translucent: a dark shape under a pale wash shows through (also in front and plan, where hidden parts must still be drawn for the poses). `paper` covers about two thirds per layer: lay one or two `s.glaze(…, "paper", …)` of the same contour under a pale wash that hides something dark. Two identical bodies behind each other (left and right tap in the elevation) double the wash: take the hidden one out of that view (`p.s.views[E_] = [shape for shape in p.s.views[E_] if shape["id"] not in hidden]`). On a concave white form (bowl, tub) the second wash lies inside on the side of the light, upper left.

## 2. How it is drawn, per scale

1 mm on paper = 50 / 100 / 200 / 500 mm. Smallest wash (minor extent) 15 / 30 / 60 / 150 mm; smallest reserved light 25 / 50 / 100 / 250 mm; shortest pencil stroke 50 / 100 / 200 mm / none. Smaller parts are dropped or merged, never drawn smaller. A thin member that must stay (tube, strap, string) is one brush line of the smallest width with no second wash.

| 2D layer | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|
| first wash with pencil (`s.wash`, role `body`) | one per form | one per form, small forms merged | **one per mass** | **one per object, at most 2 to 3** |
| second touch, no line (`s.glaze`, role `texture`), lower right | one per form | one per major form | one loose touch across a mass group | one drop, lower right third |
| third step (`shadow-blue` glaze, `sepia` core) | where the form turns away | one, deepest corner | none | none |
| reserved paper (hole via `holes=` or `paper` shape) | every light | lights ≥ 0.5 mm on paper | the one biggest | none |
| pencil details (`s.pencil`) | 5 to 25 | 2 to 6 | ≤ 2 | none |
| accents / traces of use | all | about half | 2 to 4 dots or one touch | the one sign of the object, or none |
| ground stroke, thickness | 30 mm | 50 mm | 100 mm | 200 mm (a dash of 4 to 5 points) |
| contour points of a form | 14 to 20 | 8 to 12 | 6 to 9 | 5 to 7 |
| shapes per view without ground | 10 to 45 | about half | 4 to 18 | **2 to 6** |

- **Line.** Pencil only round first washes. Second washes never carry a line and stay inside the contour by ≥ 0.15 mm on paper (8 / 15 / 30 / 75 mm), much more on the lit upper left. Leave a contour open by dropping the pencil: make a first wash `role="texture"` where the lit edge should dissolve, and draw 1 to 2 open `s.pencil` strokes instead.
- **Wobble** 1 to 2 % of the size of the form: bow straight members by 5 to 20 mm, shift each corner by a few mm, never a ruled rectangle, never a true circle (`ring(cx, cy, [6 to 8 hand radii])`). Mark lifted-brush corners with `K` as third element of a point (feet, L-shaped shades, notches); without `K` few points round into a blob.
- **Shade side.** Shade a form on the lower right of the view that shows it flat: vertical boards and doors in `front` (toward +z, the asset's left), horizontal tops in `plan` (toward +x and −z), everything else in `elevation` (toward +x). Edge-on views get no second wash.
- **Blooms and pooling.** A bloom is a small scalloped `s.glaze` of 5 to 8 points in the full pigment that crosses a joint or sits under a fixing; pooling is a narrow `sepia` or `shadow-blue` glaze hugging the lower right inside edge. Never a hatch, never a dot grid.
- **Ground.** `s.ground(view, id, bone, points)`: a horizontal stroke under the object in both elevations, a puddle to the lower right (+x, −z) in plan; it lies outside the envelope. Bind it to a bone that never moves.
- **Traces of use as motifs** (take them from `K/reports/<slug>.md`): dent = one open pencil arc plus a `sepia` drop below it; rust = sienna bloom that runs down from a fixing; peeling paint = `paper` holes with one sienna touch inside; patched or replaced slat = one member in `yellow-ochre-pale` among the greyed ones; scorch = `neutral-tint` cloud with `sepia` core; scratch on stainless = one `ultramarine` stroke; moss = `sap-green` touch on the upper edge; worn lacquer on brass = `burnt-sienna` over `yellow-ochre` where hands hold it; chipped enamel = `neutral-tint` chip with a rust ring. Keep the one strongest trace down to 1:200 as a single touch; at 1:500 only if it is the sign of the object.

**3D per scale.** First wash = a soft body (loft, ellipsoid, capsule, softened box; no sharp edge, axes wander a few mm). Second touch = a smaller body of its own in the second swatch, role `texture`, standing proud of the first on the same shadow side: 4 to 20 / 8 to 30 / 15 to 50 / 30 to 120 mm. A second-touch body on a thin shell (U-shaped pedestal, tub wall) is itself thin (about 35 mm) and narrower than the face, or it fills the hollow and paints the whole face blue. Paper lights are `paper` patches. Pencil details are thin `graphite` capsules, role `detail` (1:50 and 1:100 only). Ground washes are not modelled. Solids typical: 18 to 60 / 10 to 40 / 6 to 20 / 2 to 8, one per form of the 2D of the same scale.

## 3. Library calls

Script `K/🧰️aquarell/<slug>.py`, run `python3 K/🧰️aquarell/<slug>.py` from anywhere (not through `slot.py`; the board fetches the rig facts itself on first run, about 20 s). It writes `S/🗂️catalog/<folder>/<slug>/🎭️styles/aquarell/🔣️.json`, one call of `write` per scale, other scales untouched. `STAFFAGE_STYLE_OUT=<dir>` redirects the output for experiments. Tested skeleton to copy: `K/🧰️aquarell/example-skeleton.py`.

```python
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, soft, blob, stroke, slab, lathe, cut, turn
from garden import Garden          # Kit + world-placed lofts
from ra33_joinery import pool      # switches named shapes and solids to role texture
board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
p = Garden("<folder>/<slug>", 200, INK)   # INK = {"key": (material id of the asset, swatch, tone 0..1)}
s = p.s                                    # the Sheet: s.bones, s.materials, s.ruler[str(scale)] = realistic boxes per view + rest box
```

Coordinates are rest-pose metres: elevation (x ahead, y up), front (z left, y up), plan (x ahead, z left). Paint order `z` is a number per shape (higher = on top).

Flat 2D (the canon way, full control of contour; elevation points are carried into the bone frame, so they follow poses in the side view):
- `s.wash(view, id, bone, points, swatch, tone, z, role="body", curve=True, hatch=None, holes=())` first wash; `curve=False` = straight segments through hand-bowed points (tubes, boards).
- `s.glaze(view, id, bone, points, swatch, tone, z)` second wash; `s.pencil(view, id, bone, points, z, closed=False)`; `s.ground(view, id, bone, points)`.
- Tones used by the canon: first wash 0.8 to 0.95, second 0.65 to 0.7, core 0.5, rubber 0.45.
- A first wash without a line (dark thin members, dots at 1:200 and 1:500) is `s.wash(…, role="texture")`; only `s.wash` takes `holes=`. Ids are unique per view across all bones (the board stops on a duplicate).
- A third step on white is a second, smaller `shadow-blue` glaze over the first (they add up).

One body for drawing and model at once (same sections in 2D and 3D, silhouette deviation 0 %, follows every pose in all views):
- `p.cloud(id, bone, ink, z, *rings)` rings `(x, y, z, half_x, half_z[, exponent])` stacked upward in world metres; give 3 to 5 rings with wandering centres and extents; exponent 4 to 6 = pillow board, none = round. Exponent 16 with two rings is the ruled box to avoid.
- `p.dab(id, bone, ink, z, (x, y, z), (rx, ry, rz))` a round touch; `p.branch(id, bone, ink, z, *(x, y, z, r))` one brush line through world points (tubes, pipes, strings, bows); `p.tube/p.soft/p.disc` take bone-frame points `(u, v, w, …)`.
- `pool(p, {ids})` afterwards makes those bodies second washes (no line). Place them a few cm toward the shadow side so they stand proud.
- Solids only: `p.add(blob(id, bone, material, swatch, at_uvw, radii, role=, tone=), stroke(id, bone, material, swatch, p0, p1, r0, r1), soft(id, bone, material, swatch, sections, limb=False), slab(id, bone, material, swatch, size, at, round=), lathe(id, bone, material, swatch, [[axial, radial]…], axis, origin), cut(id, bone, material, swatch, profile, plane, lo, hi))`, all in the frame of the bone; `p.local(bone, (x, y, z))` converts a world point.
- `p.write(decisions, volume_decisions, notes)` with `decisions = {"essence", "proportions", "simplified", "omitted"}` each `text(en, de)`; drawing and volume get their own texts per scale (what merged, what went, painted widths), never a copy of 1:50. `notes` = provenance `text(en, de)`.

**Rig.** Every shape and solid names one bone of the asset (`s.bones`); nothing else is needed for poses and clips, they animate the bone. One body per moving part (door leaf, lid, wheel, slide, pedal) on its own bone at every scale, also at 1:500, so every pose and clip still moves it; a merged wash rides on the proximal bone. A flat `s.wash` on a hinged bone does not swing in front and plan: use `p.cloud`/`p.branch` bodies for parts whose opening matters; on a sliding bone (prismatic) flat washes follow in all three views. No `weights` needed when no body spans a joint.
**Paint order in poses.** `z` is the truth at rest. In a pose two shapes of different bones swap when their real depth reverses. A flat shape in front or plan has the depth of its elevation twin (a filled shape with the same id on the same bone), without a twin the depth of its bone origin; a flat shape in the elevation lies in the plane of its bone origin; a `cloud`/`branch` has its true depth. So: give every flat front and plan shape that must be covered or cover in a pose the id of its elevation shape (also underlays: add an invisible `paper` twin in the elevation; pencil strokes do not count as twins), and draw a part that moves sideways into or behind another one (a trap into its pedestal) flat, not as a cloud, or it jumps in front. Shapes of the same bone never swap: a lid that must cover its content when shut needs its covering face as a body of its own with the true rest order (model: the lid edge in `used-french-horn.py`).

## 4. Budgets, validators, order of work

THE tool (foreground, not wrapped in `slot.py`, it takes its slots itself, about 50 s):
`python3 K/🧰️aquarell/review.py <slug> [--scales 50,100,200,500] [--pose ID | --clip ID --t S] [--no-2d] [--no-checks]`
It runs both checks, the painted 2D sheet and the 3D contact sheets and leaves `K/🗑️generated/aquarell/<slug>/<slug>-2d.png` and `-3d.png`; look at both with Read. Inner loop: `--scales 200 --no-checks`. At the end: full run, then `--pose` and `--clip … --t` at 1:50, then `python3 K/slot.py $BUN K/publish.ts <slug>`, then the checks again (`manifest-styles-mismatch` must be gone), report section, delete `K/🗑️generated/aquarell/<slug>/`.

Rules that bite:
- `FLAT` lofts only work on world-aligned bones; a body on an upright bone (u = up) needs the default limb loft. A `p.cloud` much longer in z than in x (board, cleat) becomes a lens in plan: draw it as `p.tube` along z with an exponent. Python 3.9 fails on very long source lines with umlauts (`Non-UTF-8 code`): break the line.
- `style-envelope`: 2D box per view and 3D box per axis within **8 %** of the realistic asset of the same scale, at rest; ground shapes excluded. Print `s.ruler[str(scale)]` first and place the outermost points on it.
- Silhouette 3D against your own 2D ≤ **5 %** per view; the number compares only the outer box edges, so a wrong contour inside the box passes: compare the pink silhouette panels of the 3D sheet by eye (2D lines over the 3D fill). It is 0 % for `cloud`/`dab`/`branch` bodies. For flat `s.wash` shapes model the solid to the same outermost points; second washes, pencil and paper patches inside the first wash cost nothing; a proud second-wash body must also be covered in 2D (extend the glaze or keep it inside the first body in that view).
- `style-range-invalid`: `validRange` must equal the asset's (the board copies it). `style-volumes-mismatch`: all four scales need drawing and volume. `style-swatch-unknown`, `style-material-unknown` (material must be an id of the asset), `style-bone-unknown`, `style-view-empty` (every view needs a shape), duplicate ids per view (the board stops).
- Volume kernel: a `lathe` profile that is off the axis at both ends (a ring) repeats its first point as the last; `cut(…, taperTo=[a, b])` scales about the centroid of the profile, not about the bone origin (the realistic asset does the same: read its true extents per part from `asset.representations[<scale>]`, the report may not say them); every `rx`/`ry`/radius > 0, loft sections in order along the body, profiles not self-crossing, bodies on the ground touch y = 0 and do not sink below the realistic minimum.
- Never show a part the realistic drawing of that scale has dropped (compare with `asset.representations[<scale>]`).

Fastest order: (1) read the report section and the rig, list bones, materials, poses; (2) fix INK and the three steps per material from section 1; (3) draw **1:200 first** (one wash per mass, one touch) until it reads, then 1:500 (2 to 6 shapes), then 1:100, then 1:50 with all traces; each scale its own function with its own numbers; (4) full review, pose, clip; (5) publish, checks, report.

## 5. Mistakes of earlier modellers

- The same part list at four scales (functions `scale50` … `scale500` that differ by a few deleted lines): forbidden, and the reason for the grey grid at 1:500. Count: more than 6 outlined shapes per view at 1:500 or more than 18 at 1:200 is wrong.
- Ruled boxes and true ellipses with flat fills: no second wash, no sway. Every form needs at least a bowed edge; every mass at every scale needs its darker touch on the lower right.
- Every slat, picket, tile, string or pane outlined: paint the field as one wash and suggest the repeat with 2 to 5 open pencil strokes (1:50), 1 to 2 (1:100), none below; the one replaced or broken member stays as a colour touch.
- Second washes given role `body` (a pencil ring round every shadow) or shade laid on the upper left.
- Thin members drawn at true width: below the smallest wash they vanish or flicker; paint them 0.3 mm on paper and say the painted width in `proportions`.
- Manual top `z` for parts that move: order by real depth, otherwise an opened door paints behind its frame in a pose.
- Ground stroke bound to a moving or tipping bone (it flies with the pose) or counted into the envelope (use `s.ground`, role `ground`).
- Decisions copied across scales or between drawing and volume; German missing; provenance date and author left at the library defaults (set `board.AUTHOR`, `board.CREATED`).
- Editing shared code, the registry, the realistic asset or another style's file; converting or scaling the realistic geometry or a finer scale.
- Checking only numbers: 0 % deviation and `ok` validators were reported for sheets that look like technical drawings. Look at the painted 2D sheet at true paper size (right strip of the 2D PNG): the 1:500 figure must read as a pale blot with a dark drop on a blue dash.

## 6. Best model per family

For the look, always the three canon sheets. Per family:

| Family | Hand to follow | Sibling for inventory, bones, materials only |
|---|---|---|
| crate / pallet stack | `cafe-chair.py` (boards: pale wash, sienna touch, cool corner) | `reclaimed-parquet-crate.py`, `reclaimed-brick-pallet.py` |
| window / door | `city-car.py` (glass reserved as paper holes with reflections, hinged panels) | `reclaimed-sandstone-window-surround.py`, `tilt-window.py`, `sliding-door.py` |
| sheet-metal box appliance | `city-car.py` (pale above, full pigment band low, cool glaze under the sill) | `used-washing-machine.py`, `used-air-water-heat-pump-monobloc.py` |
| tubular furniture | `cafe-chair.py` (each tube one brush line, no second wash) | `used-park-armchair.py` (uses `branch` + `pool` rust rubs; too many outlines at 1:500) |
| brass instrument | `street-lamp.py` (tapering stroke with shade and pooled core, sign accent) | `used-trumpet.py` (tube runs as `branch`) |
| wooden instrument | `cafe-chair.py` | `used-violin.py`, `used-classical-guitar.py` |
| timber park structure | `cafe-chair.py` for members, `street-lamp.py` for posts and plinths (`granulation`) | `used-slide-tower.py`, `used-backrest-park-bench.py` |
| wheeled object | `city-car.py` (tyres as freehand `ring`, paper hub, `lathe` tyre on the wheel bone) | `shopping-trolley.py`, `city-bicycle.py` |
| round vessel / pipes | `street-lamp.py` (column: shade + core; plan as freehand ring with paper hole) | `used-buffer-storage-tank.py`, `used-expansion-vessels.py`, `ra41_spun.py` (`spin` lathe) |
