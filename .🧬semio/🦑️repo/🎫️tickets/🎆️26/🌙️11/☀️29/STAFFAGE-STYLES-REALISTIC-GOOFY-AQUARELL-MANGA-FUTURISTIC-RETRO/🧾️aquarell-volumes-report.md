# 🧾️ Aquarell volumes report

`rendition.volumes["50"]` is handcrafted for all six aquarell renditions (`S/🗂️catalog/<category>/<asset>/🎭️styles/aquarell/🔣️.json`, S = `🎓️teaching/🏛️architecture/🧍️staffage`). Only these six files were edited; each got one new `volumes` key, the rest of the file is untouched.

## How it was modelled

Every number is placed by hand in one sheet per asset (`🧰️aquarell-volumes-<asset>.py`). `🧰️aquarell-volumes-board.py` only spells the JSON (shorthand for the six solid kinds, the loaded-brush tip of the 2D board, a world point carried into its bone frame) and writes the `volumes` key. Nothing is converted from the realistic solids or extruded from the 2D shapes. Figure and cat reuse the hand-placed sections of my own 2D soft bodies, so 2D and 3D are the same figure.

Rebuild and look: `sh 🧰️aquarell-volumes-shot.sh <slug> [--pose <id> | --clip <id> --t <s>]` (sheet, then the shared `🧰️styled-model-preview.ts`). The tree sheet needs `bun 🧰️aquarell-frames.ts 🗑️generated/aq-frames.json` first. `🧰️aquarell-volumes-extents.ts` prints the world extents of the 2D body shapes (the ruler), `🧰️aquarell-volumes-look.ts` is my own quick look, written before the shared preview existed.

## The aquarell rules in 3D (one hand for all six)

1. **First wash = soft body.** Every form is a loft or ellipsoid in the pale swatch of the 2D first wash, round at both ends like a loaded brush stroke; axes wander by a few millimetres, no ruled edge, no sharp corner.
2. **Second wash = a body of its own, proud on the shadow side.** The stronger pigment of the 2D drawing (role `texture`) is a smaller body that swells 4 to 20 mm out of the first wash where the drawing has it (light from the upper left of the side view), so the two-tone wash is there from every angle without any texture. The coolest glaze (`shadow-blue`) and the pooled core (`sepia`) are a third step.
3. **Bare paper is the light**: `paper` patches on car roof and bonnet, hubs, sneakers, bib, muzzle, socks.
4. **Foliage is wash clouds**: clusters of lumps per foliage bone.
5. **Sparse graphite**: a few thin strokes (door lines, grain, drawstrings, whiskers), marked `texture`.
6. Same swatches as the 2D shape of the same part; `material` is the physical material of the asset.

## Per asset

Envelope = styled against realistic body at rest (tolerance 8 %). Silhouette = edge deviation of the 3D silhouette against my 2D rendition (elevation / front / plan), both from the shared preview. Kernel volume validators: ok for all six, in every pose and clip tried.

| Asset | Solids | What it is | Envelope x / y / z | Silhouette vs 2D |
|---|---|---|---|---|
| standing-adult | 41 | one brush-stroke body per limb segment (hoodie, hood, seat, sleeves, forearms, mitten hands, thighs, shanks, sneakers with sole), front spindles of stronger pigment, sepia hair cap and fringe, dot eyes, nose, graphite mouth, drawstrings, pocket edges, knee folds | 2.4 / 0.5 / 2.5 % | 1.0 / 0.4 / 1.0 % |
| apple-tree | 73 | 26 pale sap-green lumps in seven clouds, 10 sap-green and 4 blue lumps low right, 5 ochre sun lumps up left, 14 apples, root flare, trunk, leader, four limbs with sienna shade | 0.3 / 0.1 / 0.6 % | 0.3 / 1.1 / 0.8 % |
| domestic-cat | 52 | one ochre body per bone, far legs in warm sienna, belly shade, 5 saddle stripes, 3 tail rings, paper bib, muzzle, socks, pink inner ears, eyes, nose, whiskers | 1.3 / 0.6 / 0.0 % | 1.6 / 0.4 / 0.9 % |
| cafe-chair | 25 | each tube one ultramarine stroke, four apron rails, pillow boards (seat, backrest, rail) with sienna second wash and blue touch, graphite grain | 0.4 / 0.1 / 0.1 % | 0.4 / 0.2 / 0.4 % |
| city-car | 63 | pale loaf cabin on a shoulder; flank, nose and tail in full alizarin proud below the belt (the gaps are the wheel arches, the dark underbody the wells), blue sill glaze, window pads with deep reflections, paper lights, bonnet and tailgate on their hinges, boot pad, tyres, hubs and spokes on the wheel bones | 0.2 / 0.7 / 0.1 % | 0.6 / 0.5 / 0.2 % |
| street-lamp | 18 | tapering column stroke with neutral-tint shade and sepia core, pillow plinth with shade and cool glaze, bracket, strut, pebble lantern, ochre lens and pale halo, three fins | 0.0 / 0.0 / 0.8 % | 0.2 / 2.1 / 0.5 % |

## Rig check

Every solid is bound to one bone (no solid spans a joint: each limb segment, tail segment and tube is its own overlapping body, so no `weights` were needed). Checked with the shared preview, validators ok and envelope inside tolerance in each: standing-adult `pointing` and clip `fanning` 0.5 s; domestic-cat `sitting-tail-wrapped` and clip `walk-cycle` 0.3 s; city-car `hatch-open` (4.5 % in x, the realistic tailgate swings further out); apple-tree clip `gust` 0.6 s; street-lamp clip `pole-sway-in-gust` 0.5 s; cafe-chair `tilted-on-two-legs`. Looked at: car `hatch-open`, adult `fanning`, cat `walk-cycle`, and all six default poses. Nothing detaches.

## Previews

`🗑️generated/styled-3d/aquarell/<slug>-contact.png` (plus `-axo-front-left|front-right|back-left|top.png`, `-silhouette-elevation|front|plan.png`), last rendered in the default pose of each asset.

## Open issues

- **Ground washes are not modelled.** The ultramarine ground strokes and puddles of the 2D are paint on the paper and lie outside the envelope; as solids they would break `style-envelope`.
- **Sneakers ride on the toe bone** (as in the 2D), so a pose that rolls the foot keeps the shoe flat.
- **Hoodie is rigid on the torso** and covers lumbar and pelvis; a strong bend of the waist would let it cut through the seat. No pose of the asset does that today.
- **Car wheel arches** are gaps between flank, nose and tail, not cut arcs; from the side the wheel-well wash reads as a rectangle behind the tyre rather than an arc.
- **Tree plan** is rounder than the lobed 2D plan (0.8 % edge deviation); the 2D views themselves disagree about the depth of some clouds.
- **Lamp front** is 2.1 % narrower than the 2D front, whose halo is drawn wider than the lantern.
- The preview shows swatch colour without the style `look`; outline and roughness have to be judged again once the engine draws styled volumes.

## Follow-up

- `🧰️aquarell-author.py` now carries an existing `rendition.volumes` over verbatim when it rewrites a rendition (as manga and retro do), so rerunning the 2D sheets never drops the 3D. Verified on street-lamp: `python3 🧰️aquarell-author.py street-lamp` left the file byte-identical, all 18 solids still there, volume validators ok.
