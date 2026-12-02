# 🧾️ Futuristic · Chunk 03-humans (worker futuristic-c)

Five renditions written new: `S/🗂️catalog/👤️humans/{elderly-with-cane, hiker-with-trekking-poles, jogger, kneeling-gardener, leaning-person}/🎭️styles/futuristic/🔣️.json`,
each with `representations` and `volumes` at 1:50, 1:100, 1:200 and 1:500, except `kneeling-gardener`, which has 1:50 and 1:100 only: its realistic
representation is `unavailable` at 1:200 and 1:500 (below the printable feature), so by scale rule 7 the style has no drawing and no body there.

Method, bench and tools are those of `🧾️futuristic/02-humans.md` (one script of literal numbers per asset `T2/🧰️futuristic/<slug>.py`, one function per scale;
every part one solid on its bone, the same in the 3D body and in the three drawings). New in the bench: `ground()`, a setting panel (ground solid, outline and
light seams in 2D, outside the envelope like every ground shape), used for the wall of the leaning person.

## Result (`🧰️futuristic/🧰️check.ts --poses`: schema ok, `validateRendition` no issue for all five; `T2/🧰️check-volumes.ts`: 0 volume issues)

Counts are 2D shapes per view / 3D solids. 3D envelope at rest against the realistic body of the scale; 2D envelope = worst view in the default pose.
Silhouette 3D against 2D is 0.0 % by construction (≤ 0.7 % where the ground panel is in the picture).

| Asset | 1:50 | 1:100 | 1:200 | 1:500 | 3D envelope worst axis | 2D envelope worst view | Worst pose (2D) |
|---|---|---|---|---|---|---|---|
| elderly-with-cane | 62 / 74 | 35 / 47 | 22 / 25 | 15 / 15 | 1.8 / 3.7 / 3.9 / 3.5 % | 1.9 / 3.8 / 4.7 / 3.5 % | 4.8 %; 8.1 % at 1:500 (`cane-planted`, plan) |
| hiker-with-trekking-poles | 75 / 89 | 43 / 57 | 24 / 27 | 16 / 16 | 1.4 / 1.4 / 1.4 / 3.3 % | 1.1 / 3.0 / 3.3 / 2.1 % | 3.3 % |
| jogger | 73 / 89 | 40 / 54 | 22 / 27 | 16 / 16 | 1.5 / 1.1 / 1.3 / 0.1 % | 1.1 / 1.4 / 2.6 / 5.2 % | 3.9 %; 8.1 % at 1:500 (`stretch-stand`, plan) |
| kneeling-gardener | 76 / 89 | 43 / 54 | — | — | 0.1 / 0.1 % | 2.3 / 4.1 % | 4.4 % |
| leaning-person | 67 (plan 64) / 78 | 35 (32) / 46 | 24 / 27 | 17 / 17 | 1.8 / 1.3 / 1.9 / 1.6 % | 4.9 / 4.6 / 4.6 / 5.2 % | 10.4 % (`pushing-off`, plan) |

Poses and clips measured beyond the default pose (validators clean, nothing detaches): elder `resting-on-cane`, `cane-gait` 0.6 s; hiker `uphill-stride`,
`uphill-walk` 0.7 s; jogger `flight-l`, `stretch` 6 s; gardener `dig-cycle` 0.8 s; leaning person `phone-call`, `push-off` 2 s. Contact sheets looked at:
leaning person 1:50, gardener 1:50.

## What was built

- **elderly-with-cane**: stooped elder in a plated jacket suit: jacket skirt with raised pocket plates under a waist seam, bowed chest shell with breast plate and
  chevron, three-tier helmet with a forward peak (the flat cap) over a cyan visor (the glasses), light staff with handle plate, lit cyan segment and magenta tip
  on the cane bone, companion shard.
- **hiker-with-trekking-poles**: trekker with cargo plates on the thighs, dark boot shafts with a cyan light, lug soles, breast plate between four dark strap plates,
  peaked helmet, chamfered pack module with lid, pocket plate and cyan light on the daypack bone, two light poles (grip, shaft, cyan lock band, dark lower shaft,
  cyan basket disc, tip) on the pole bones, companion shard.
- **jogger**: same rig and measures as the dancer, drawn as its own figure: stride suit with quad plates, a cyan stride light behind each thigh, calf shells, heel
  lights, a raised run belt with a cyan buckle, a diagonal cyan sash light across the chest under the chevron, wristbands, a streamlined helmet with a cyan brow
  bar (the headband) and crest, arm display, companion shard.
- **kneeling-gardener**: work suit with knee patch plates, rolled sleeves over dark arms, flared glove cuffs with a cyan band, flat gloves with a thumb, an octagonal
  brim hat with a faceted crown and a cyan band over a face shell with visor, a trowel with a light blade, a chamfered kneeling pad with a cyan edge light, a faceted
  trug in three tiers with cyan rim lights, handles and three hologram shards (the weeds), companion shard behind the back (the brim covers the shoulder).
- **leaning-person**: plated hoodie suit with a pouch plate, two cyan drawstring lights, a folded hood module with a cyan light on the back, a helmet with a raised
  cuff band (the beanie), and the wall as a ground panel: a navy block in 3D, an outline with three cyan seams in 2D (no seams at 1:200 and 1:500).

## Open issues

- **Non-default poses above 6 % against the realistic drawing** (the validator measures the default pose, which is inside the tolerance everywhere): leaning person
  `pushing-off` 9.4 / 10.4 / 7.7 / 7.3 % (the realistic open hand on articulated finger bones against my rigid finger plate on the hand bone, on a plan extent of
  about 0.5 m), jogger 1:500 `stretch-stand` 8.1 % and elder 1:500 `cane-planted` 8.1 % (hand merged into the 0.125 m forearm plate).
- **Hands without finger bones**: elderly-with-cane and leaning-person have articulated finger bones in the realistic 1:50; the renditions carry palm, thumb and
  one rigid finger plate on the hand bone, so fingers do not curl (the doctor of chunk 02 does use the finger bones).
- **Trowel in the ground**: in `kneeling-weeding` and the dig clip the light blade reaches 10–19 mm below y = 0, as the realistic trowel digs.
- **Poles and staff** are thinner than the strut limit at the coarse scales (staff 0.05 / 0.06 m, poles 0.04 / 0.05 m at 1:200 / 1:500) to stay poles.
- **Wall panel**: role `ground`, so it is outside the envelope and unfilled in 2D; if the wall should be a filled futuristic panel, the envelope rule for ground
  shapes has to be decided by the coordinator.
- Stepped chamfers, circular plan of revolved limbs and the preview limits as in `02-humans.md`.
- **Manifest**: the rows of the five assets must list `futuristic` (coordinator). No registry change needed.
