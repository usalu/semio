# 🧾️ Manga modelling report

S = `🎓️teaching/🏛️architecture/🧍️staffage`. Style id `manga`.

## Deliverables

- Style document: `S/🗂️catalog/🎭️styles/manga/🔣️.json`
- Renditions (representation "50", validRange 20–75): `S/🗂️catalog/<category>/<slug>/🎭️styles/manga/🔣️.json` for
  `👤️humans/standing-adult`, `🌳️vegetation/apple-tree`, `🐕️animals/domestic-cat`, `🛋️furniture/cafe-chair`, `🚜️vehicles/city-car`, `🪑️objects/street-lamp`.
- Ticket tools (inputs, kept): `🧰️manga-author.py` (serialiser: frame change of the side elevation to bone-local, ground lift, rounding), the hand-drawn coordinate sheets
  `🧰️manga-style.py`, `🧰️manga-<slug>.py` (six), `🧰️manga-eval.ts` (real evaluator dump, rest and every pose), `🧰️manga-preview.py` (own painter, envelope print),
  `🧰️manga-validate.ts` (ajv + `validateStyle` + `validateRendition`), `🧰️manga-shot.py` (contact sheets of the real `🧰️render-approval.ts` output per mode).

Rebuild: `python3 🧰️manga-author.py && node --experimental-transform-types 🧰️manga-validate.ts`.

## Design decisions

- **Palette (closed, 4 inks)**: `black` (spot black, #0e0e0e), `tone-dark` (50 % screentone, #bcbcbc), `tone-light` (20 %, #e7e7e7), `white` (#ffffff). The greys are chosen by relative
  luminance (0.5 / 0.8) so the paint engine derives the dot coverage. Dark variant is a true negative (white ink, black paper). Ink #0e0e0e, paper #ffffff.
- **Pens 1:50**: body 0.2, detail 0.09, texture 0.04, glazing 0.09, ground 0.2 mm. `paint.outline.roles = body, detail, glazing, ground`: shapes of role `texture` have no key line
  in the solid views. That is how the tapered G-pen strokes work: every fold, stripe, whisker, bark line, glint and shadow plane is a **filled shape** of role `texture`
  (helper `K` in the author tool builds the swelling outline from a hand-placed pen path), so it tapers to nothing with no outline around it.
- **Paint**: `tone` (dot 0.22 mm, spacing 0.3 mm, 45°), outline uniform, round cap, miter join, light azimuth 135°.
- **Hatches**: `kake` (parallel, 55°) and `kakeami` (crossed, 35°); `kakeami` is used on the concrete slab of the lamp.
- **One shadow rule**: light from the upper left of the paper in every view; faces turned right or down are a hard plane: spot black on objects and jeans, 20 % tone on white cloth, fur and car body.
- **People**: spiky spot-black hair with white zigzag highlight, eyes about a fifth of the face height with white glint under a heavy lash, nose as a point, folds as single tapered strokes.

## Per asset

| Asset | Shapes (elev / front / plan) | Notes |
|---|---|---|
| standing-adult | 57 / 63 / 28 | Arms are revolved solids in all three views, hands extruded (palm on `hand`, three fingers on `middle-proximal`, index on `index-proximal`, thumb on `thumb-metacarpal`), legs revolved in front and plan. Regions `hoodie`, `jeans`, `sneakers`, `face-skin`, `hair`, `hand-skin` fuse adjacent segments into one silhouette. |
| apple-tree | 103 / 95 / 76 | Seven scalloped leaf masses, one per foliage bone (helper `S`: hand-placed bump joints, round bumps, sharp cusps). Black canopy underside, jagged black trunk shadow, black apples with glint. |
| domestic-cat | 59 / 53 / 58 | White tabby. Side elevation hand-drawn per bone; front and plan use hand-typed lofts for trunk and limbs and revolved tail segments. Contour pen halved via `penMm` (body 0.1, detail 0.05) because the animal is 15 mm long on paper. |
| cafe-chair | 12 / 17 / 9 | White frame, black shadow planes, apron and stretcher; seat and slats 20 % tone; grain as tapered strokes. |
| city-car | 45 / 21 / 17 | Black glass with white diagonal glints, 20 % tone below the shoulder crease, blade spokes on the wheel bones, hatch and bonnet on their own bones, tapered cast-shadow stroke (role `ground`). |
| street-lamp | 16 / 13 / 13 | White mast with one long black shadow plane, black fittings, two-plane luminaire with lens glint, kakeami slab. |

## Validation

- `🧰️manga-validate.ts`: style document and all six renditions pass the style schema (ajv) and `validateStyle` / `validateRendition` with no issue.
- Envelope (tolerance 0.05, default pose, worst edge per view): standing-adult 1.5 / 2.5 / 2.5 %, apple-tree 0.2 / 0.3 / 2.0 %, domestic-cat 0.1 / 0.5 / 1.2 %,
  cafe-chair 0.1 / 0.1 / 0.1 %, city-car 0.1 / 0.2 / 0.7 %, street-lamp 0.7 / 0.0 / 0.0 %.
- Rendered with the real `🧰️render-approval.ts --style manga` (light-solid and light-line written for all 18 views) and inspected as PNG (headless Chrome; no rsvg-convert on this host).
- Non-default poses checked with the real evaluator: human `pointing`, `arms-crossed`, `hands-warming` (all three views stay within 3.5 % of the realistic box; the pointing arm and index
  finger follow in elevation, front and plan); cat `sitting-tail-wrapped`, `walk-phase-2`, `play-bow` (within 2.2 %).

## Round 3 (after the paint engine update)

- **Style document**: every swatch states `"treated": true` (all four inks go through the tone paint; black and white come out flat by their luminance). `outline.lineRoles` left absent on purpose:
  in the line views the tapered strokes read as their hairline contour.
- **Tree**: the crown carries real screentone again (20 % on the turned-away side of each mass, 50 % for the mass deep in the crown, 20 % for the lower core); the pen-hatch workaround is gone.
- **Car**: the lower body is one 20 % tone plane again (plus a thin crease line), the plan body is 20 % tone under the white roof and bonnet.
- **Cat**: a spiky forehead tuft (hand-drawn, on the head bone) now stands between the ears in the front view and hides the tail tip behind it.
- **Human, folds**: the elbow and shoulder folds are tapered strokes typed in the local frame of their bone (`KL`) and placed as half-revolved solids, so they ride on the arm in every pose
  (checked in `pointing`: the fold stays a crease on the raised arm in the front view).
- **Human, plan**: cuffs and thumbs left out of the plan, hood in 20 % tone with two shoulder-seam strokes, smaller hair mass and highlight, wider face wedge with the nose point; arms,
  shoulders, head and the toes of the shoes now read as separate things.
- Re-validated (schema + `validateStyle` + `validateRendition`: no issues, envelopes unchanged: worst 2.5 %), re-rendered with `🧰️render-approval.ts --style manga` and inspected
  **light-solid, light-line and dark-solid for all six assets** (contact sheets via `🧰️manga-shot.py --mode solid|line|dark`). The dark variant is a clean negative; the line views are legible.
- Poses re-checked: human `pointing`, `arms-crossed`, `hands-warming` within 3.5 %, cat `play-bow` within tolerance.

## Remaining issues

1. Shadow planes (role `texture`) are outlined as hairlines in the line views, because `lineRoles` cannot tell them from the tapered strokes of the same role; it reads as light construction lines.
2. The human plan stays a small drawing (10 mm on paper); the hair mass necessarily covers most of the head.
3. My own preview painter only approximates region merging and hidden lines; the real renderer is the reference.
