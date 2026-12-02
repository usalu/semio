# 🧾️ Retro, chunk 01-humans (worker retro-b)

Five humans, each at 1:50, 1:100, 1:200 and 1:500, 2D (`representations`) and 3D (`volumes`), new files
`S/🗂️catalog/👤️humans/<slug>/🎭️styles/retro/🔣️.json` (`S` = `🎓️teaching/🏛️architecture/🧍️staffage`).

## How they are made

- One script per asset with every number set by hand, one function per scale: `T2/🧰️retro/<slug>.py`. Nothing is read from the realistic shapes or
  solids; `retro-b-study.ts` only supplies rest frames, valid ranges and the realistic extents to learn proportions from.
- `T2/🧰️retro/retro_b_board.py` (helpers only): a part is written once and stands both as the shape of the drawing and as the solid of the body
  (`turned` = revolved shape + revolve solid, `loft` = loft shape + loft solid, `slab` = extruded shape + extrude solid). The three views and the 3D
  body are therefore one figure in every pose and clip by construction; flat shapes are used for the three seam strokes of the ball and the two
  apron straps only.
- Same hand as the approved standing adult: inverted-wedge torso (boxy loft, exponent 3.5), every limb one lathe-turned taper of about a third with
  a ball at the joint, flat mitten hands, pointed shoes on foot and toe bone, egg head, brown-black as structure, teal and burnt orange as masses,
  mustard as accent, cream skin with a key line. Light from upper left through the style paint.
- Tools: `retro-b-proof.ts` (validateRendition, 2D proof in elevation, front, plan, line and dark view, two axonometric views, 3D silhouette over
  the 2D drawing), `retro-b-envelope.ts` (the table below), `retro-b-schema.ts` (ajv), `retro-b-crop.py`, `retro-b-stack.py`, `retro-b-look.py`.

## Result

Shapes = elevation / front / plan. Envelope 2D = largest edge deviation per view against the realistic drawing of the same scale in the default pose
(elevation / front / plan); 3D = per axis against the realistic body at rest (lateral / up / ahead). Tolerance 10 %. Silhouette = 3D body against
the 2D drawing in the default pose, largest of the three views.

| Asset | Scale | Shapes | Solids | Envelope 2D % | Envelope 3D % | Silhouette % |
|---|---|---|---|---|---|---|
| barista | 1:50 | 39 / 41 / 39 | 41 | 2.3 / 1.9 / 2.2 | 3.7 / 0.0 / 2.7 | 0.2 |
| | 1:100 | 30 / 30 / 30 | 30 | 2.2 / 0.9 / 2.2 | 3.5 / 0.2 / 3.0 | 0.2 |
| | 1:200 | 21 / 21 / 21 | 21 | 5.2 / 0.4 / 2.4 | 3.3 / 0.2 / 0.5 | 0.2 |
| | 1:500 | 16 / 16 / 16 | 16 | 4.6 / 1.4 / 3.2 | 0.8 / 0.2 / 2.4 | 0.2 |
| basketball-player | 1:50 | 40 / 40 / 40 | 40 | 0.5 / 1.7 / 1.4 | 0.5 / 0.0 / 0.5 | 0.0 |
| | 1:100 | 30 / 30 / 30 | 30 | 0.5 / 1.5 / 1.5 | 0.3 / 0.0 / 0.6 | 0.4 |
| | 1:200 | 19 / 19 / 19 | 19 | 0.3 / 0.8 / 0.8 | 0.2 / 0.1 / 0.1 | 0.0 |
| | 1:500 | 15 / 15 / 15 | 15 | 0.6 / 0.3 / 1.1 | 0.2 / 0.0 / 0.9 | 0.0 |
| child-on-kick-scooter | 1:50 | 49 / 49 / 49 | 49 | 1.4 / 0.1 / 1.4 | 0.0 / 0.0 / 0.0 | 0.0 |
| | 1:100 | 36 / 36 / 36 | 36 | 1.9 / 0.1 / 1.9 | 0.0 / 0.0 / 0.6 | 0.0 |
| | 1:200 | 22 / 22 / 22 | 22 | 0.2 / 1.1 / 1.1 | 1.1 / 0.0 / 1.1 | 0.0 |
| | 1:500 | 19 / 19 / 19 | 19 | 0.3 / 0.3 / 0.3 | 0.0 / 0.0 / 0.5 | 0.0 |
| construction-worker-with-shovel | 1:50 | 40 / 40 / 40 | 40 | 0.9 / 2.0 / 1.1 | 1.4 / 0.8 / 1.2 | 0.0 |
| | 1:100 | 30 / 30 / 30 | 30 | 0.6 / 0.8 / 1.3 | 1.6 / 0.4 / 2.3 | 0.0 |
| | 1:200 | 19 / 19 / 19 | 19 | 0.7 / 2.0 / 1.9 | 1.6 / 0.6 / 2.8 | 0.0 |
| | 1:500 | 16 / 16 / 16 | 16 | 3.6 / 2.2 / 1.0 | 1.3 / 0.7 / 1.4 | 0.0 |
| courier-with-hand-truck | 1:50 | 49 / 49 / 49 | 49 | 1.1 / 0.1 / 1.1 | 0.0 / 0.0 / 0.4 | 0.0 |
| | 1:100 | 36 / 36 / 36 | 36 | 1.1 / 0.0 / 1.1 | 0.0 / 0.0 / 0.4 | 0.0 |
| | 1:200 | 23 / 23 / 23 | 23 | 1.0 / 0.0 / 1.1 | 0.0 / 0.0 / 0.6 | 0.0 |
| | 1:500 | 20 / 20 / 20 | 20 | 0.8 / 0.7 / 0.9 | 0.0 / 0.1 / 0.6 | 0.0 |

Validation (all five, all four scales): ajv against `S/🧬️schema/🎭️style/🔣️.json` ok; `validateRendition` against the registry on disk 0 issues
(bones, swatches, materials, ranges equal to the asset's, 2D envelope, kernel volume validators, 3D envelope); `T2/🧰️check-volumes.ts --style retro`
"all valid (5 files)"; `T2/🧰️check-styles-all.ts --style retro` reports nothing for these five (its one problem is the manifest row of another
worker's asset). Ground contacts: soles, wheels and the planted blade rest on y = 0 in the default poses (envelope y deviation ≤ 0.8 %).

Poses and clips opened as proof sheets besides the default pose at every scale (nothing detached, 3D silhouette on the 2D drawing ≤ 0.4 %):

| Asset | Pose | Clip instant |
|---|---|---|
| barista | `serving-cup` (1:50) | `serve-to-guest` 2.3 s (1:50, 1:200) |
| basketball-player | `jump-shot-release` (1:50) | `dribble` 0.25 s (1:100) |
| child-on-kick-scooter | `pushing-off` (1:50) | `kick-and-glide` 0.6 s (1:100) |
| construction-worker-with-shovel | `resting-on-shovel` (1:50) | `dig-cycle` 1.8 s (1:100) |
| courier-with-hand-truck | `parked-upright` (1:50) | `push-walk` 0.4 s (1:100) |

## Per asset

- **barista** — teal wedge top, burnt-orange apron (trapezoid bib on `torso`, flared skirt with a mustard pocket on `pelvis`), brown-black cigarette
  legs with mustard socks and pointed flats, egg head, brown-black hair helmet (cap + fringe) with a turned bun on `hair-bun` and a mustard ribbon,
  rouge dots, mustard jug with spout and handle on `milk-jug`, cream cup with coffee disc and handle on `cup`. 1:100 drops mouth, rouge, straps,
  ribbon, merges nose, spout, handles. 1:200 one hair helmet, bun, jug as the one accent, cup; hands unlined. 1:500: 16 parts, no vessels (89 and
  92 mm, below the 100 mm feature), three inks.
- **basketball-player** — teal wedge jersey (chest on `chest`, waist on `torso`) with a mustard chest hoop, flared shorts with waistband, bare cream
  tapers, mustard socks, pointed brown-black boots, cap sleeves, ears, mustard headband under a flat-top crew cut, burnt-orange ball (turned sphere)
  with three seams (strokes in 2D, three thin discs in 3D; the ball never rotates in any pose). 1:200: shorts leg is the whole thigh, hoop widened to
  55 mm. 1:500: bare limbs keep their key line (see open issues).
- **child-on-kick-scooter** — teal jacket wedge with flared hem and mustard zip, brown-black leggings, pointed mustard sneakers, egg head with rouge,
  mustard helmet dome, ponytail (loft along its path), burnt-orange satchel with pocket; scooter on `frame`: burnt-orange surfboard deck, round
  fender, brown-black boomerang neck, needle stem with a mustard clamp, fork plates, struts, handlebar with mustard grips, wheel discs on the wheel
  bones with mustard hubcaps and a star that shows the roll. 1:200: one bent stem from the deck, T-bar, discs. 1:500: everything thin 80 mm.
- **construction-worker-with-shovel** — burnt-orange wedge vest with two cream band hoops and two cream braces (slabs through the vest), teal work
  clothes, brown-black knee pads and round-toed boots with shaft, mustard mitten gloves, moustache, mustard hard hat with brim and fin ridge (in the
  tilted frame of `head`), shovel on `shovel`: mustard needle shaft, brown-black wedge grip and socket, teal pointed blade. 1:200: one band, hat with
  brim merged, shaft 40 mm, blade 36 mm thick. 1:500: shaft and blade 80 mm thick, shaft brown-black.
- **courier-with-hand-truck** — burnt-orange wedge jacket with two cream band hoops, teal trousers, brown-black boots with shaft and mittens, teal
  peaked cap with mustard band; hand truck on `hand-truck` and `truck-lift`: two tapered rails, handle bar, teal oval back board (replaces the three
  braces), toe plate, struts, axle, tyre discs with cream "whitewall" hubs; parcels on `parcels`: mustard, cream, mustard boxes with brown-black tape
  loops. 1:200: two boxes, rails 36 to 40 mm. 1:500: rails and handle 80 mm, both boxes mustard, cap brown-black.

## Deviations from `🎚️retro-scale-rules.md` (deliberate) and open issues

- **Counts above the ladder at 1:200 and 1:500.** 1:200 has 46 to 51 % of the 1:50 shapes and 1:500 has 38 to 41 % (ladder: 30 to 45 % and 10 to
  25 %). The floor "never below one shape per bone that still moves" decides: these figures have 16 to 19 moving bones (two arms and legs of three
  or two segments, trunk, head, and a prop of one to three bones) against 39 to 49 shapes at 1:50.
- **Ink count at 1:500.** Child, worker and courier keep one mustard accent of at least 100 mm (helmet 230 mm, hard hat 250 mm, parcels) besides
  three inks, following rule 3 of the ladder; barista and player have three inks.
- **Key line at 1:500.** The basketball player's bare cream arms and shanks keep `detail` at 1:200 and 1:500 (the ladder asks for the head only):
  unlined cream limbs vanish on the cream paper and the figure would be a floating jersey and boots.
- **Unlined cream at 1:200.** The barista's and child's cream hands are `body` (no key line) as the ladder asks, so in the side elevation they do
  not show against the paper; the jug, cup and handlebar still tell where they are.
- **Heads carry a heavy key line at 1:200 and 1:500** (pen 0.16 and 0.14 mm on a head of 0.9 and 0.36 mm): at 1:500 the head prints nearly as a dark dot.
  A thinner `detail` pen for 1:500 in the registry (0.1 mm as the rules first proposed) would help; not changed by me.
- 1:100 heads merge the neck as a narrow foot of the egg; it reads as a long head from the front in upright poses.
- The scooter's and the truck's wheels are discs without a cut-out; the truck wheels ride on `truck-lift` and therefore do not roll (as in the asset).
- No `weights` are used: every part rides on one bone and overlaps its neighbour at the joint, as in the approved retro adult.
- Clips were opened at one instant each, not over their whole length.

## Registry

Nothing needed beyond what is there now: pens for 100, 200, 500 and the swatches `teal-flat` and `burnt-orange-flat` are in
`S/🗂️catalog/🎭️styles/retro/🔣️.json`. The manifest rows of the five assets need `retro` in `styles` (coordinator, `T1/🧰️manifest-styles.py`).
