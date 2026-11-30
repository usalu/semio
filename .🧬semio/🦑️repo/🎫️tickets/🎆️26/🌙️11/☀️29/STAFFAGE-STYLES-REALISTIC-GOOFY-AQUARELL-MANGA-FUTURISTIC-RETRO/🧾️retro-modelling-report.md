# 🧾️ Retro Modelling Report

Style `retro`: mid-century 1950s–60s print illustration. `S` = `🎓️teaching/🏛️architecture/🧍️staffage`.

## Deliverables

| File | Content |
|---|---|
| `S/🗂️catalog/🎭️styles/retro/🔣️.json` | style document |
| `S/🗂️catalog/👤️humans/standing-adult/🎭️styles/retro/🔣️.json` | 26 / 28 / 24 shapes (elevation / front / plan) |
| `S/🗂️catalog/🌳️vegetation/apple-tree/🎭️styles/retro/🔣️.json` | 46 / 42 / 41 |
| `S/🗂️catalog/🐕️animals/domestic-cat/🎭️styles/retro/🔣️.json` | 42 / 42 / 38 |
| `S/🗂️catalog/🛋️furniture/cafe-chair/🎭️styles/retro/🔣️.json` | 7 / 11 / 9 |
| `S/🗂️catalog/🚜️vehicles/city-car/🎭️styles/retro/🔣️.json` | 24 / 17 / 17 |
| `S/🗂️catalog/🪑️objects/street-lamp/🎭️styles/retro/🔣️.json` | 10 / 9 / 6 |

Ticket-local tools (inputs, kept): `🧰️retro-author.py` (the drawing board: every coordinate is set by hand there, helpers only bend
hand-set control points into curves and express a world point in the frame of its bone), `🧰️retro-rings.ts` (rest frames of the rigs),
`🧰️retro-validate.ts`, `🧰️retro-render.ts` (every listed pose through the real pipeline: `evaluate` with the styling, `depict`,
`writeSvg`, in light-solid, light-line and dark-solid), `🧰️retro-proof.py` (resvg + Pillow: one PNG per asset and pose, 3 views x 3
viewpoints), `🧰️retro-build.sh` (runs all of it; proofs land in `🗑️generated/retro-real/<asset>--<pose>.png`). The first-round
painter of my own (`🧰️retro-preview.py`) is deleted; nothing is judged with it any more.

Nothing is read from the realistic shapes; the realistic drawing is evaluated only for its bounding boxes (envelope) and the rig only
for rest frames, joints and bone lengths.

## Style document

| Field | Value | Why |
|---|---|---|
| `envelope.tolerance` | 0.1 | the renditions stay within 5.6 % (cat whiskers); `validateRendition` passes for all six |
| `pens.50` | body 0.28, detail 0.2, texture 0.13, glazing 0.13, ground 0.4 | medium even key line; `body` only shows in the line views |
| `hatches` | `shade` (dots 45°, 0.45 mm, pen 0.16), `rule` (lines 0°, 0.7 mm, pen 0.18) | explicit halftone for crown cores, sill and mast shadow; ruled tint for the grille |
| `swatches` | `cream` #f3e3b8, `mustard` #dba21c, `teal` #1c8582, `burnt-orange` #cb5422, `brown-black` #2d1e15 (dark variants slightly lifted, brown-black → #7a6250), plus `mustard-flat` (the mustard ink, same colours) | the four spot inks on cream |
| `swatch.treated` | true: `mustard`, `teal`, `burnt-orange`; false: `cream` (unprinted stock: faces, bumpers, roof, paws stay clean), `brown-black` (spot black), `mustard-flat` (small cat parts) | halftone only where a shape is large enough to carry a screen |
| `ink` / `paper` | #2d1e15 on #fbf4e2; dark: #f3e3b8 on #211710 | key plate and stock |
| `paint.fill` | `halftone` spacing 0.4 mm, 45°, misregister 0.22 mm | a fine screen reads as a tint on small shapes (0.55 mm looked like freckles on the face) |
| `paint.outline` | factor 1, round, round, `uniform`, `roles: [detail]`, `lineRoles: [body, detail, glazing]` | solid views: only `detail` prints on the key plate; line views: masses, details and glass are outlined, `texture` never is |
| `paint.light` | azimuth 135° | shared upper-left light |

Tone convention (luminance, as in the assets: 0 dark, 1 light): cream 0.92, mustard 0.68, burnt-orange 0.5, teal 0.4, brown-black 0.1.

## Rules kept across all six assets

- **Key-line rule**: four behaviours on four roles.
  `body` = colour mass: no outline in solid views, outlined in line views.
  `detail` = key line in both (0.2 mm; open strokes state `penMm` 0.13): used only where a shape would otherwise be lost, i.e. cream
  on cream paper (skin, car cabin and bumpers, lamp plinth and lens, cat paws, leaves), a part lying on its own colour (sleeves on
  the torso, bonnet and fin on the hull), and the open strokes (welt, wiper, mouth, whiskers).
  `glazing` = glass: flat, unoutlined in solid, outlined in line views.
  `texture` = a marking that is colour only: never outlined, so it disappears from the line views (cat bib, muzzle, chin, nose,
  pupils, inner ears, brow chevron). No other asset uses it.
- **Taper rule**: everything that carries tapers: human limbs and cat limbs/tail are lathe-turned tapers (`revolved` solid with
  `mirror` about the own bone, ball ends at joints, flat cuffs), chair legs, lamp mast, tree trunk and limbs are straight tapers.
- **Atomic shapes**: kidney chair back, boomerang lamp bracket and chair back in plan, triangular torso, wedge cat head, tail fins,
  lollipop crown discs, almond leaves/eyes.
- **Colour roles**: brown-black is structure (legs, trunk, shoes, tyres, hair), teal and burnt orange are the big masses, mustard
  is the accent (tie, socks, hubcaps, finial, bracket), cream is skin, highlights, bumpers, paws.
- **Pose safety**: every moving part is either a 3D solid (`revolved`, `extruded`, `loft`) placed identically in all three views, or
  a flat shape bound to the one bone it rides on; the same ids are used across views so front/plan shapes find their depth twin.
  Paint order is set per view where the views need it (cat legs/head, human arms and hands).
- **`penMm`**: only the cat states it (0.13 for every shape, 0.1 for the paws): it is 15 mm long at 1:50 and the 0.28 mm body pen of
  the line views would close its joints. No other asset overrides a pen.

## Per asset

- **standing-adult** — triangular burnt-orange torso (shoulders 0.41 m, waist 0.24 m), teal tapered trousers with mustard socks,
  pointed brown-black shoes (foot + toe bone), pebble head with quiff, one-dot eye, nose wedge, mustard tie and cream collar in the
  front view. Hands are one mitten (`lateralScale` 0.5); finger bones carry nothing.
- **apple-tree** — seven ellipsoids (one per `fol-*` bone) drawn as ovals in each view from one centre/radius triple, so the three
  views agree; teal and mustard alternate, the two cores carry the `shade` hatch; the brown-black skeleton (flare, trunk, leader,
  eight scaffold tapers, four spurs) is printed over the crown; 16 apples and 7 cream almond leaves ride on the foliage bones.
- **domestic-cat** — mustard tabby: trunk as three lofts along the spine, 18 turned leg segments, five turned tail segments with a
  brown-black tip, cream paws/bib/muzzle, four wedge stripes (chevrons in plan), wedge head, triangle ears, teal almond eyes with slit
  pupils, whiskers in the front view. The whole cat is unoutlined mustard in the solid views (only the cream paws carry a key
  line). Only the three trunk lofts (rump, loin, ribs with chest) take the halftone; limbs, tail, neck, head and ears are
  `mustard-flat`. The stripes are short wedges (depth 39 to 44 mm) that stay on the back in every pose looked at. Paint order is set per view (near legs
  on top in the elevation, forelegs and head on top in the front, body over legs in the plan).
- **cafe-chair** — four splayed tapered legs, side stretchers, teal seat pad with a welt line, mustard kidney back with two buttons
  on a V of two posts; in plan the back is a boomerang behind a soft trapezoid seat.
- **city-car** — burnt-orange hull with round wheel arches and tail fins, cream cabin, roof and bumpers, teal glass, cream speed
  flash, mustard lamps, whitewall tyres with a mustard hubcap and a four-point star that shows the roll (wheel bones). Bonnet and
  tailgate (with its window) are `extruded` plates on their hinge bones, so `bonnet-open` and `hatch-open` are right in all views.
- **street-lamp** — cream plinth, teal needle mast (240 → 84 mm) with brown-black sleeve, mustard band, mustard finial and a
  `shade` strip on the shadow side, mustard boomerang bracket with a pierced eye, teal saucer lantern with a cream lens.

## Validation

`node --experimental-transform-types --no-warnings 🧰️retro-validate.ts`:

- ajv (third-party oracle) against `S/🧬️schema/🎭️style/🔣️.json` (+ `S/🧬️schema/🔣️.json`): style document and all six renditions valid.
  ajv cannot resolve the non-URI `$id`s `semio.staffage/v2` / `semio.staffage-style/v1` against each other, so the script loads both
  schemas with an absolute prefix in memory.
- `validateStyle` and `validateRendition` (`S/🔨️modules/🗂️catalog/🎭️styles`): no issues for the style and all six renditions.

Envelope at the default pose (largest relative edge deviation per view, tolerance 0.1). The figures were measured in the first round; the later edits moved no outer edge except the car's plan bumpers (inwards), and `validateRendition` re-checks the envelope on every build:

| Asset | Elevation | Front | Plan |
|---|---|---|---|
| standing-adult | 0.013 | 0.022 | 0.022 |
| apple-tree | 0.002 | 0.002 | 0.002 |
| domestic-cat | 0.013 | 0.056 (whiskers) | 0.056 |
| cafe-chair | 0.003 | 0.001 | 0.008 |
| city-car | 0.004 | 0.022 | 0.002 |
| street-lamp | 0.000 | 0.000 | 0.006 |

## Rendering and review

Everything is the real renderer: `🧰️render-approval.ts --style retro` (round 4: light-solid, light-line, dark-solid, PNGs) wrote all
retro cells without an error file, and `🧰️retro-render.ts` draws the same `evaluate` / `depict` / `writeSvg` path for more poses at
a larger zoom. After the last change (round 3 below) I opened all 18 proof sheets, each with light-solid, light-line and dark-solid
in elevation, front and plan:

| Asset | Poses opened after the last change |
|---|---|
| standing-adult | `relaxed`, `pointing`, `arms-crossed`, `hands-warming` |
| apple-tree | `summer-fruit-set`, `gale-windfall` |
| domestic-cat | `standing-alert`, `sitting-tail-wrapped`, `walk-phase-2`, `play-bow`, `stretch-deep` |
| cafe-chair | `upright-empty`, `tilted-on-two-legs` |
| city-car | `parked`, `hatch-open`, `bonnet-open` |
| street-lamp | `dusk-off`, `lit-in-wind` |

The cat sheets were read at full size or two-thirds size; the other assets as side-by-side montages scaled to about 90 %. The
approval PNGs themselves (8 px/mm, default pose) were not opened one by one: the cat is 120 px long there.

Round 2 (first pass through the real renderer): halftone screen 0.55 → 0.4 mm; `shade` hatch finer and taken off the cat; roles
reassigned for `outline.roles`; chair stretchers and buttons to `body`; arms and hands given their own paint order in front and
plan; front bumper redrawn; plan bumpers tucked inside the hull.

Round 3: `treated` set per swatch (cream and brown-black flat, `mustard-flat` added for the small cat parts), which removed the dots
from the face and the spotted look of the cat; `roles` narrowed to `detail` and `lineRoles` added so the cat's markings leave the
line views; ribs and chest lofts merged (one seam less); stripes shortened so their tips no longer reach the belly when sitting.

During round 3 a failed edit let the build write the style document once without `treated` (schema-invalid); it was rewritten
valid within about a minute.

## Remaining issues

- `lineRoles` alone cannot calm the cat further: its limb segments and trunk lofts are `body`, the role every other asset needs
  outlined in line views, so the line views still show one seam per joint (like the human). What is gone are the markings and
  one trunk seam.
- `mustard-flat` is a second swatch for the same ink, there only because `treated` is per swatch, not per shape.
- Cream is untreated everywhere, so the car's cream roof and cabin carry no halftone either.
- Same-colour parts without a key line merge by design (cat legs on the trunk, teal crown discs on each other).
- The merged ribs-and-chest loft rides on `thorax-a` alone; `thorax-b` bends against it by up to 14° in the sitting pose, which
  looked fine in the five poses opened but is not guarded in others.
- The contract example says `"version": "1.0.0"`; the schema requires `"semio.staffage-style/v1"`, which the files use.
- Cat whiskers exist in the front view only; human fingers are not drawn, so finger poses (pointing index) do not show.
- Clips were not rendered, only poses. 3D volumes are not part of the rendition (follow-up per contract).
- Envelope figures in the table above are from round 1; `validateRendition` (tolerance 0.1) passes on the current files.
- Tooling ran with `node`, the provisioned `bun` under `.cache` and `uv` directly (`repo exec` did not return within two minutes).
- `🗑️generated/retro-real/` and `🗑️generated/retro-rest.json` are left for review and go with the generated folder when the ticket closes.
