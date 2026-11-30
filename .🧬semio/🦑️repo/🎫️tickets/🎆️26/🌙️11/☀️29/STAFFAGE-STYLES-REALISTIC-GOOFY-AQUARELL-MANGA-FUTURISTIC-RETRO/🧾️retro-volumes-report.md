# 🧾️ Retro Volumes Report

`rendition.volumes["50"]` is authored for all six retro renditions (`S/🗂️catalog/<category>/<slug>/🎭️styles/retro/🔣️.json`, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`).
Every solid is handcrafted for the style; nothing is read from the realistic solids or converted from the 2D shapes.

## Tools (ticket folder, kept)

| File | Purpose |
|---|---|
| `🧰️retro-volumes-author.py` | the workbench: every solid as literal numbers (world rest metres or bone frame); helpers only express a hand-set point, axis or section in the rest frame of its bone and fair hand-set stations into curves. `python3 🧰️retro-volumes-author.py [chair lamp tree car human cat]` rewrites only `rendition.volumes` of the file |
| `🧰️retro-volumes-preview.sh` | `sh 🧰️retro-volumes-preview.sh <slug> [--pose … / --clip … --t … / --px-per-mm …]`: runs `🧰️styled-model-preview.ts` for retro with the provisioned bun |
| `🧰️retro-author.py` (changed) | the 2D drawing board now carries `volumes` over when it rewrites a rendition; three 2D corrections below |

Needs `🗑️generated/retro-rest.json` (`node --experimental-transform-types --no-warnings 🧰️retro-rings.ts rest 🗑️generated/retro-rest.json`).

## Result per asset

Envelope = largest per-axis deviation of the styled body from the realistic body at rest (tolerance 0.1). Silhouette = edge deviation of the 3D silhouette from the retro 2D drawing (elevation / front / plan), default pose.

| Asset | Solids | Envelope | Silhouette vs. 2D | Poses and clips looked at |
|---|---|---|---|---|
| standing-adult | 29 | 3.7 % (z) | 0.8 / 0.6 / 0.1 % | `relaxed`, `pointing`, clip `shiver` 0.4 s |
| apple-tree | 48 | 0.2 % | 0.0 / 0.0 / 0.0 % | `summer-fruit-set`, `gale-windfall` |
| domestic-cat | 48 | 5.1 % (z) | 0.5 / 0.2 / 0.7 % | `standing-alert`, `sitting-tail-wrapped`, clip `walk-cycle` 0.3 s |
| cafe-chair | 14 | 0.6 % | 0.9 / 0.3 / 0.4 % | `upright-empty`, `tilted-on-two-legs`, clip `tip-back` 0.5 s |
| city-car | 43 | 2.1 % (z) | 1.1 / 1.5 / 1.6 % | `parked`, `hatch-open`, clip `park-and-open-hatch` 3 s |
| street-lamp | 9 | 0.6 % | 0.2 / 0.6 / 0.0 % | `dusk-off`, `lit-in-wind` |

All six: kernel volume validators ok, style validators (volumes) ok, `🧰️retro-validate.ts` (ajv + `validateStyle` + `validateRendition`) without issues. Nothing detached or exploded in the poses and clips above.

## What was built

- **standing-adult** — burnt-orange inverted-wedge torso (boxy loft, shoulders 0.41 m, waist 0.24 m), teal hips block and brown-black belt hoop, every limb segment the lathe-turned taper of the drawing (thigh, shank, mustard sock, sleeve, forearm), flat mitten hands, pointed shoes as lofts on foot and toe bone, cream pebble head, nose wedge, brown-black hair cap with quiff, two eye beads, mouth rod, cream cone collar, mustard tie plate lying on the chest.
- **apple-tree** — seven foliage ellipsoids (centres and radii of the 2D ovals, one per `fol-*` bone, teal and mustard), turned root flare and trunk, leader and twelve scaffold limbs and spurs as tapered rods between the rig joints, two hidden limbs for the plan star, 16 apple beads and 7 cream almond plates laid on the skin of their ball.
- **domestic-cat** — mustard trunk as three lofts with rounded rump and chest, neck loft, 18 turned leg segments with cream paws, five turned tail segments with a brown-black tip, wedge head and cream muzzle as faired lofts, pyramid ears with burnt-orange inner pyramids, teal eye beads with slit pupils, cream bib and chin, four saddle stripes as hoops that surface only on the back, four whisker rods (`slender`).
- **cafe-chair** — four splayed legs turned as tapers (16 → 42 mm), two round stretchers, teal pillow pad of two tapered plates whose seam is the welt, mustard kidney back of two lobes turned 12° to each other (boomerang in plan) on a V of two tapered posts, two brown-black buttons.
- **city-car** — one faired burnt-orange hull loft, dark half-disc wheel arches, teal glass canopy loft, cream floating roof, cream B and C pillar hoops, door-line hoop, speed-flash band, two tail fins with mustard lamps, pontoon headlamps, grille bar, three-part bumper bars front and rear, bonnet lid (plan-shaped plate on `bonnet`), tailgate with window on `hatch`, four wheels on the wheel bones (tyre, whitewall, hubcap, four-point star that shows the roll).
- **street-lamp** — cream plinth with pyramid frustum, turned teal needle mast (240 → 84 mm), brown-black sleeve and mustard band as turned collars, mustard finial ball, mustard boomerang bracket as a plate with a real pierced eye, teal saucer lantern (turned oval, `lateralScale`), cream lens.

## 2D corrections made so 2D and 3D are one figure (`🧰️retro-author.py`, renditions rewritten)

- apple-tree: apples and leaves moved sideways onto the skin of their ball (front and plan positions; elevation unchanged except apple 16 and leaves 3, 4, 5, 7). Before, most lay inside the ellipsoids and would be invisible in 3D.
- city-car: tyres in front and plan from z 0.63–0.812 to 0.775–0.96, so the wheels stand in front of the round hull.

## Open issues

- The preview draws `glazing` solids translucent; the car canopy and hatch window therefore show the hull through the glass there. The contract's styled look paints swatches opaque, which is what the retro drawing wants; not verified in the engine yet.
- Car: the wheel arches are dark discs on an uncut hull (the loft kernel has no cut-outs), and the 2D elevation still shows the arch as a cut. The A pillar and windscreen frame are not modelled; the canopy is all glass at the front.
- Chair: the kidney back wraps forward by 4 cm at its ends in 3D (as the 2D plan says), while the 2D elevation draws it as a thin sliver; the overlay shows that as magenta in front of the back.
- Tree: the scaffold limbs are inside the foliage balls in 3D (the 2D prints them over the crown as the key plate); only trunk and limb bases show from outside.
- Print effects have no 3D counterpart and are left out: halftone strips and cores, the ruled grille, misregister.
- Cat at 1:50 is 15 mm long; pupils, nose and whiskers are below any printable feature and only read in close-ups.
- Torso rides on `torso` alone and the cat ribs on `thorax-a` alone, as in the 2D rendition; no `weights` are used.
- Clips were checked at one instant each, not over their whole length.

## Preview paths

`🗑️generated/styled-3d/retro/<slug>-{axo-front-left,axo-front-right,axo-back-left,axo-top,silhouette-elevation,silhouette-front,silhouette-plan,contact}.png` (default pose, last run), poses and clips as contact sheets in `🗑️generated/retro-volumes/poses/<slug>--<pose|clip>.png`, console logs in `🗑️generated/retro-volumes/<slug>.txt`.
