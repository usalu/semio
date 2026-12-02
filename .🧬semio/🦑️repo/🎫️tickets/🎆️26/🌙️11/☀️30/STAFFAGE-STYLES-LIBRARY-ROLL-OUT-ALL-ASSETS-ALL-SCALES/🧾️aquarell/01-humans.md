# 🧾️ Aquarell · chunk 01-humans (worker aquarell-b)

Five figures in action, each handcrafted at 1:50, 1:100, 1:200 and 1:500, 2D (elevation, front, plan) and 3D body.
S = `🎓️teaching/🏛️architecture/🧍️staffage`, T2 = this ticket. Files written (new, nothing else touched):

| Asset | Rendition | Sheet (every number placed by hand) |
|---|---|---|
| barista | `S/🗂️catalog/👤️humans/barista/🎭️styles/aquarell/🔣️.json` | `T2/🧰️aquarell/barista.py` |
| basketball-player | `S/🗂️catalog/👤️humans/basketball-player/🎭️styles/aquarell/🔣️.json` | `T2/🧰️aquarell/basketball-player.py` |
| child-on-kick-scooter | `S/🗂️catalog/👤️humans/child-on-kick-scooter/🎭️styles/aquarell/🔣️.json` | `T2/🧰️aquarell/child-on-kick-scooter.py` |
| construction-worker-with-shovel | `S/🗂️catalog/👤️humans/construction-worker-with-shovel/🎭️styles/aquarell/🔣️.json` | `T2/🧰️aquarell/construction-worker-with-shovel.py` |
| courier-with-hand-truck | `S/🗂️catalog/👤️humans/courier-with-hand-truck/🎭️styles/aquarell/🔣️.json` | `T2/🧰️aquarell/courier-with-hand-truck.py` |

## How it was drawn and modelled

- Same hand as the approved standing adult: a pale first wash inside the pencil per form, a spindle of full pigment on the shadow side
  (ahead and to the figure's left), bare paper as the light, sparse graphite, an ultramarine stroke on the ground.
- Board `T2/🧰️aquarell/humans-board.py` (mine, beside `board.py` of aquarell-a): one hand-placed soft body is at once the `loft` shape of
  elevation, front and plan and the `loft` solid of the model, so the 2D and the 3D of a scale are one figure by construction (silhouette
  deviation 0.0 to 1.4 %). The board only lays the spline of the hand through the placed sections, rounds the ends like a loaded brush tip,
  ranks the washes and spells the JSON. Nothing is read from the realistic shapes or solids; the realistic asset was read with
  `T2/🧰️aquarell/📏️ruler.ts` for extents, bone frames and pivots only.
- Every scale has its own placed sections (4 to 7 per body at 1:50, 2 to 5 at 1:100, 2 to 4 at 1:200 and 1:500) and its own list of bodies,
  following `T2/🎚️aquarell-scale-rules.md`.
- Rebuild: `<bun> 🧰️aquarell/frames.ts 👤️humans/<slug>` and `<bun> 🧰️aquarell/pose-b.ts <slug>` once, then `python3 🧰️aquarell/<slug>.py`.
  Look: `sh 🧰️aquarell/sheet-b.sh <slug> "50 100 200 500"` (real pipeline: three views with the style paint, two axonometrics of the styled
  body, enlarged and at paper size, with every check) or `<bun> 🧰️aquarell/👀️look-b.ts --asset <slug> --scale <n> [--pose | --clip --t] [--view]`.
  `🧰️aquarell/🔢️order-b.ts` prints the paint order of a view and the cycles of the depth ordering.

## Per asset

| Asset | What it is |
|---|---|
| barista | Alizarin jersey top and ultramarine jeans behind a yellow-ochre waxed apron (bib skinned to torso and lumbar, skirt carried by the pelvis), sepia hair with a bun, paper sneakers, a paper cup with a burnt-sienna coffee disc in the left mitten and a neutral-tint milk jug with spout, loop handle and paper light in the right. 1:500: head with hair touch, torso wash, apron with its drop, a leg wash and shoe touch per side, two forearm strokes, cup and jug. |
| basketball-player | Yellow-ochre jersey (chest and waist body) and ultramarine shorts with wide legs, bare limbs in pale burnt sienna with a warm second wash, cropped sepia hair under a paper headband, paper high-tops with an alizarin flash, the ball a pale sienna sphere with a full burnt-sienna cap and three graphite seams. Ground stroke on the `court` bone. |
| child-on-kick-scooter | Sap-green zip jacket, ultramarine leggings, alizarin helmet with two vent strokes over a yellow-ochre ponytail, ochre backpack with pocket, paper sneakers; scooter: pale grey deck with sepia grip tape, neutral-tint brush lines for neck, fork, stem and handlebar, sepia grips and wheels with a pale hub. Ground stroke on the `frame` bone. |
| construction-worker-with-shovel | Yellow-ochre hi-vis vest with graphite reflective bands and braces, ultramarine sleeves, neutral-tint trousers with deeper knee pads, sepia boots (shaft on the foot bone, cap on the toe bone), burnt-sienna gloves, a helmet reserved as bare paper with a pale blue shade and a peak; shovel: one pale sienna brush line, sepia grip, thin grey blade. One ground stroke under each boot (the stride keeps them apart). |
| courier-with-hand-truck | Alizarin softshell jacket with two graphite bands and zip, ultramarine work trousers, sap-green cap with brim, grey gloves, sepia boots; hand truck in ultramarine brush lines (rails, handle, braces, struts, axle), pale blue toe plate, sepia tyres with pale hubs; three yellow-ochre parcels as soft boxes with a full ochre shade and a burnt-sienna tape each. One ground stroke under the courier, one under the truck. |

## Counts, envelope, silhouette (default pose for 2D, rest for 3D; tolerance 8 %, silhouette limit 5 %)

| Asset | Scale | 2D shapes E / F / P | 3D solids | 2D envelope E / F / P (max edge, %) | 3D envelope lateral / up / ahead (%) | Silhouette 3D vs 2D E / F / P (%) | validateRendition |
|---|---|---|---|---|---|---|---|
| barista | 1:50 | 56 / 55 / 56 | 55 | 4.1 / 1.3 / 4.1 | 3.3 / 0.0 / 1.8 | 0.0 / 0.2 / 0.2 | ok |
| barista | 1:100 | 35 / 35 / 35 | 34 | 4.1 / 0.5 / 4.1 | 3.3 / 0.1 / 1.6 | 0.0 / 0.2 / 0.2 | ok |
| barista | 1:200 | 21 / 21 / 21 | 20 | 1.0 / 0.8 / 3.4 | 2.8 / 0.1 / 2.0 | 0.0 / 0.2 / 0.2 | ok |
| barista | 1:500 | 14 / 14 / 14 | 13 | 2.4 / 2.4 / 3.9 | 2.9 / 0.1 / 2.5 | 0.0 / 0.3 / 0.3 | ok |
| basketball-player | 1:50 | 50 / 50 / 49 | 49 | 0.7 / 0.4 / 0.8 | 0.3 / 0.3 / 0.5 | 0.0 / 0.2 / 0.2 | ok |
| basketball-player | 1:100 | 38 / 38 / 37 | 37 | 0.6 / 0.4 / 0.6 | 0.9 / 0.3 / 0.7 | 0.0 / 0.0 / 0.0 | ok |
| basketball-player | 1:200 | 20 / 20 / 19 | 19 | 1.6 / 0.9 / 1.6 | 0.2 / 0.3 / 1.2 | 1.4 / 0.0 / 1.4 | ok |
| basketball-player | 1:500 | 17 / 17 / 17 | 16 | 1.6 / 1.2 / 1.6 | 0.2 / 0.3 / 0.2 | 1.4 / 0.0 / 1.4 | ok |
| child-on-kick-scooter | 1:50 | 58 / 57 / 58 | 57 | 0.4 / 0.8 / 0.8 | 0.8 / 0.1 / 0.6 | 0.1 / 0.1 / 0.0 | ok |
| child-on-kick-scooter | 1:100 | 38 / 38 / 38 | 37 | 0.4 / 1.5 / 1.5 | 1.5 / 0.2 / 0.6 | 0.0 / 0.0 / 0.0 | ok |
| child-on-kick-scooter | 1:200 | 23 / 23 / 23 | 22 | 0.4 / 0.7 / 0.7 | 0.7 / 0.2 / 0.4 | 0.0 / 0.0 / 0.0 | ok |
| child-on-kick-scooter | 1:500 | 16 / 16 / 16 | 15 | 0.4 / 4.3 / 4.3 | 4.1 / 0.2 / 0.8 | 0.0 / 0.0 / 0.0 | ok |
| construction-worker-with-shovel | 1:50 | 49 / 48 / 49 | 47 | 0.8 / 1.1 / 3.0 | 0.5 / 0.1 / 1.9 | 0.0 / 0.2 / 0.2 | ok |
| construction-worker-with-shovel | 1:100 | 36 / 36 / 36 | 34 | 0.8 / 3.7 / 3.7 | 0.6 / 0.1 / 2.6 | 0.0 / 0.0 / 0.0 | ok |
| construction-worker-with-shovel | 1:200 | 20 / 20 / 20 | 18 | 1.3 / 3.0 / 3.1 | 0.6 / 0.1 / 2.4 | 0.0 / 0.0 / 0.0 | ok |
| construction-worker-with-shovel | 1:500 | 19 / 19 / 19 | 17 | 0.8 / 3.8 / 3.8 | 0.4 / 0.1 / 2.4 | 0.0 / 0.0 / 0.0 | ok |
| courier-with-hand-truck | 1:50 | 63 / 62 / 63 | 61 | 0.7 / 0.5 / 0.7 | 0.5 / 0.2 / 0.7 | 0.1 / 0.1 / 0.0 | ok |
| courier-with-hand-truck | 1:100 | 43 / 43 / 43 | 41 | 0.7 / 0.5 / 0.7 | 0.5 / 0.2 / 0.6 | 0.0 / 0.0 / 0.0 | ok |
| courier-with-hand-truck | 1:200 | 26 / 26 / 26 | 24 | 0.6 / 0.1 / 0.7 | 0.1 / 0.2 / 0.6 | 0.0 / 0.0 / 0.0 | ok |
| courier-with-hand-truck | 1:500 | 18 / 18 / 18 | 16 | 0.7 / 0.8 / 0.8 | 0.1 / 0.1 / 0.7 | 0.0 / 0.0 / 0.0 | ok |

The table was measured before the last two edits (barista forearm strokes at 1:200 and 1:500 lengthened by 2 cm; role of the 1:500 legs
changed from `texture` to `body`). After them every file was rebuilt and re-checked (below), the envelope numbers of those two barista scales
were not printed again; shape and solid counts are unchanged. Shape counts include the ground strokes (one per view; two for worker and courier).

Valid range of every scale equals the asset's (20–75, 75–150, 150–350 or 150–330, 350–1000 or 330–1000).

## Validation (final state)

- `T2/🧰️check-styles-all.ts --style aquarell --asset <the five>`: styles 6, renditions 5, scales 20, **problems 0**.
- `T2/🧰️check-volumes.ts --style aquarell --asset <the five>`: **volumes: all valid (5 files)** (kernel volume validators, swatch, bone,
  material, 3D envelope).
- `T2/🧰️aquarell/schema.ts` (ajv against `S/🧬️schema/🎭️style/🔣️.json`): 5 of 5 valid.
- Ground contacts: soles, boot caps and tyres end between y = 0.000 and 0.003 m at rest (3D rest box minimum of the look tool).

## Rig check (looked at, nothing detaches; `validateRendition` ok in each)

| Asset | Pose | Clip instant |
|---|---|---|
| barista | `serving-cup` (1:50), `steaming-milk` (1:200) | `serve-to-guest` 1.2 s (1:100), `latte-art-pour` 3 s (1:500) |
| basketball-player | `jump-shot-release` (1:50) | `dribble` 0.3 s (1:200) |
| child-on-kick-scooter | `pushing-off` (1:50) | `kick-and-glide` 0.6 s (1:100) |
| construction-worker-with-shovel | `lifting-soil` (1:50) | `dig-cycle` 2.4 s (1:100) |
| courier-with-hand-truck | `walking-contact` (1:50) | `tilt-and-settle` 2.5 s (1:200) |

In these the styled 2D box follows the realistic one of the same instant within 3.6 %, with one exception found and then edited:
barista `steaming-milk` at 1:200 was 10.3 % short ahead (the hand end of the forearm stroke); the stroke was lengthened afterwards and
that pose was not measured again. Also looked at: child 1:50 `dark-solid`, worker 1:100 `light-line`, courier 1:500 `light-line`.

## Decisions that differ from or add to the scale rules

1. **Limbs at 1:500.** The rules ask for flat washes on the trunk bones with the arms inside the torso wash. These five figures act: the default
   pose carries arms and legs far from the trunk (dribble, stride, hands on a handlebar, cup and jug in front), and the 2D envelope is measured
   in that pose. So the limbs that the pose moves stay single strokes on their own bones (13 to 17 solids instead of 2 to 8). Barista and
   courier, who stand, have one rigid leg stroke per side on the thigh bone. Each 1:500 volume says so in its `decisions`.
2. **Pencil at 1:500.** With every stroke outlined the figure was a graphite smudge at paper size. Head, torso garment, legs and the main prop
   mass (ball, wheels, blade, parcel stack) are `body` (contour, so the line views show a standing figure); arms, shoes, cap or helmet touch
   and thin members are `texture` (no line).
3. **Paint order by the default pose.** The board ranks the washes of a view by what is nearer to the viewer in the **default pose**, not at
   rest, because the rest pose of these rigs (arms hanging, shovel lying sideways, cup pointing ahead) is far from what is shown. Second
   washes are authored directly above their first wash.
4. **Hair and headband per view.** Like the approved adult, the hair cap is drawn whole in elevation and plan and as a top cap in the front
   view (the 3D keeps the whole cap); the player's headband is drawn in elevation and front only (from above it would be a disc over the hair).
5. **Two ground strokes** for worker (one per boot) and courier (figure and truck).

## Open issues

- **Depth-ordering cycles in poses far from the default.** A second wash sits above its first wash although its own nearest point is deeper;
  when a third shape of another bone moves between the two, `depthOrder` finds a cycle and falls back to the authored order
  (`🔢️order-b.ts` reported 17 forced picks for the barista front view when the order was still ranked at rest; that is why ranking moved to
  the default pose, where the fallback is the wanted order). Poses that reverse many depths against both rest and default may paint a limb
  under the garment it passes in front of. Not seen in the poses and clips looked at.
- **No white on a wash of the same bone.** Washes of one bone glaze over each other, so a `paper` shape cannot lighten a wash of its own bone:
  the player's headband is a pale band tinted by skin and hair, not paper white. The worker's helmet is paper because the head ends under it.
- **3D hull outline at coarse scales.** `look.outline.widthMm` 0.1 mm is 2 cm at 1:200 and 5 cm at 1:500: the axonometric of a 1:500 figure is
  mostly graphite. Proposed registry change (coordinator / engine-hull): per-scale hull for aquarell as goofy has it
  (`look.outline.scales`, e.g. 0.1 / 0.08 / 0.05 / 0.03 mm for 50 / 100 / 200 / 500).
- **Ground strokes ride on bones** (toe, court, scooter frame, truck lift): they tilt when that bone tilts (worker's rear toe in the stride,
  truck in `tilted-back`). They are 2D only, as in the approval set.
- **Mittens and fists** do not close round handle, cup or shaft; at 1:50 the cup and the jug are partly hidden behind the mitten in the side
  elevation.
- **Courier**: rails, struts, braces and handle are ranked behind the parcels by a hand-set lift in front and plan (the nearest point of a
  long diagonal member is not where it overlaps the load); in `parked-upright` the handle may be painted under the top parcel.
- **Barista**: the apron skirt is rigid on the pelvis; a deep squat would let the thighs come through. No pose of the asset does that.

## Registry

No palette or pen change needed (pens for 100, 200 and 500 are there). One proposal: the per-scale hull above.
