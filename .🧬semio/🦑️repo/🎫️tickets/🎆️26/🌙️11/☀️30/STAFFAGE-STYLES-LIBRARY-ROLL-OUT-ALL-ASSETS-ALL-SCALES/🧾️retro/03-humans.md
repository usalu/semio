# 🧾️ Retro 03-humans (worker retro-c)

Chunk `03-humans`: `elderly-with-cane`, `hiker-with-trekking-poles`, `jogger`, `leaning-person` at 50, 100, 200, 500 and `kneeling-gardener`
with drawings at 50 and 100 and volumes at all four scales.
Files `S/🗂️catalog/👤️humans/<slug>/🎭️styles/retro/🔣️.json` (all new). Every number is typed by hand in `T2/🧰️retro/<slug>.py`
(`build(scale)`: one literal table per scale and part); `retro_c_kit.py` states each part once as 2D shape and 3D solid (see `02-humans.md`).
Study sheets: `retro-b-study.ts`, for the gardener `retro-c-study.ts` (the same, skipping scales the asset does not draw).

## Result (default pose; tolerance 0.1)

| Asset | Scale | 2D shapes E / F / P | 3D solids | 2D envelope E / F / P | 3D envelope (z, y, x) | Silhouette E / F / P |
|---|---|---|---|---|---|---|
| elderly-with-cane | 50 | 29 / 33 / 27 | 33 | 1.2 / 0.7 / 1.2 % | 0.7 / 0.1 / 1.7 % | 0.0 / 0.0 / 0.0 % |
| | 100 | 28 / 28 / 27 | 29 | 1.4 / 0.7 / 1.3 % | 0.6 / 0.2 / 1.7 % | 0.0 / 0.0 / 0.0 % |
| | 200 | 23 / 23 / 23 | 23 | 1.4 / 0.7 / 1.3 % | 0.6 / 0.2 / 1.5 % | 0.0 / 0.0 / 0.0 % |
| | 500 | 21 / 21 / 21 | 21 | 1.3 / 0.6 / 1.8 % | 0.4 / 0.6 / 1.5 % | 0.0 / 0.0 / 0.0 % |
| hiker-with-trekking-poles | 50 | 36 / 40 / 34 | 37 | 4.6 / 2.3 / 4.6 % | 2.9 / 2.3 / 0.2 % | 0.0 / 0.0 / 0.0 % |
| | 100 | 33 / 33 / 32 | 34 | 2.2 / 2.2 / 1.9 % | 2.9 / 2.3 / 0.0 % | 0.0 / 0.0 / 0.2 % |
| | 200 | 26 / 26 / 26 | 26 | 2.8 / 0.7 / 2.8 % | 2.9 / 0.1 / 0.0 % | 0.0 / 0.0 / 0.0 % |
| | 500 | 23 / 23 / 23 | 23 | 3.4 / 1.7 / 3.4 % | 3.9 / 0.1 / 0.0 % | 0.0 / 0.0 / 0.0 % |
| jogger | 50 | 30 / 34 / 28 | 32 | 2.7 / 2.0 / 2.7 % | 2.2 / 0.1 / 7.1 % | 0.0 / 0.0 / 0.0 % |
| | 100 | 29 / 31 / 28 | 31 | 3.1 / 1.7 / 3.1 % | 1.7 / 0.1 / 6.9 % | 0.0 / 0.0 / 0.0 % |
| | 200 | 23 / 23 / 23 | 23 | 3.9 / 1.1 / 4.0 % | 1.5 / 0.1 / 7.6 % | 0.0 / 0.0 / 0.0 % |
| | 500 | 17 / 17 / 17 | 17 | 3.4 / 3.6 / 3.6 % | 1.3 / 0.1 / 1.9 % | 0.0 / 0.0 / 0.0 % |
| kneeling-gardener | 50 | 40 / 41 / 38 | 41 | 1.6 / 1.7 / 0.0 % | 0.1 / 0.1 / 0.0 % | 0.1 / 0.1 / 0.1 % |
| | 100 | 37 / 37 / 36 | 38 | 2.4 / 2.8 / 0.1 % | 0.4 / 0.1 / 0.1 % | 0.0 / 0.4 / 0.4 % |
| leaning-person | 50 | 30 / 32 / 26 | 29 | 3.1 / 2.0 / 3.1 % | 1.0 / 0.1 / 2.7 % | 0.0 / 0.0 / 0.0 % |
| | 100 | 29 / 27 / 26 | 28 | 2.9 / 1.5 / 3.0 % | 0.4 / 0.4 / 2.9 % | 0.0 / 0.1 / 0.1 % |
| | 200 | 23 / 23 / 23 | 23 | 2.5 / 2.7 / 2.7 % | 0.0 / 0.2 / 1.6 % | 0.0 / 0.2 / 0.2 % |
| | 500 | 20 / 20 / 20 | 20 | 1.1 / 2.7 / 2.7 % | 0.0 / 0.1 / 1.6 % | 0.0 / 0.2 / 0.2 % |

Validation: `proof.ts` (`validateRendition`, kernel volume validators, 2D and 3D envelope): 0 issues for all 18 scales;
`check-styles-all.ts --style retro --asset …`: only `manifest-styles-mismatch` rows. One proof sheet per asset with every scale was opened.

Poses and clips checked at every scale of the asset (0 issues, silhouette at most 0.4 %):

| Asset | Pose | Clip instant |
|---|---|---|
| elderly-with-cane | `resting-on-cane` | `cane-gait` 0.6 s |
| hiker-with-trekking-poles | `uphill-stride` | `uphill-walk` 0.5 s |
| jogger | `flight-l` | `run-cycle` 0.3 s |
| kneeling-gardener | `reaching-trug` | `dig-cycle` 0.8 s |
| leaning-person | `phone-call` | `push-off` 0.8 s |

These ten were checked by numbers only (no sheet opened), unlike the default-pose sheets.

## What was built

- **elderly-with-cane** — stooped mustard tweed jacket as two lofts along `torso` and `chest` (the stoop bends with the rig), teal hips and
  tapered legs, cream sock, pointed shoes, mustard sleeves, cream mittens (the right fist on the cane at 0.7 of the open hand, because the
  hand bone rests splayed), pebble head with white (cream) hair, cream moustache, burnt-orange flat cap dome with a peak plate, three buttons,
  turned brown-black cane with a bar handle. 1:100 drops moustache, buttons, mouth; 1:200 drops face, hair, sock (cane 36 to 40 mm);
  1:500 drops neck and handle (cane 80 mm), keeps the peak because it is the forward reach of the realistic 1:500.
- **hiker-with-trekking-poles** — teal jacket wedge, burnt-orange hips and legs, dark boot shafts with rolled cream socks, lofted boots,
  fist gloves, mustard daypack loft with a dark flap on `daypack`, pack straps and zip as front cut-outs, pebble head under a mustard bobble
  cap with an orange cuff and pompom, two turned needle poles with mustard grips and baskets on `pole-l`/`pole-r`. 1:100 drops mouth, zip,
  straps, baskets; 1:200 drops face, sock, cuff, pompom, flap (poles 36 mm); 1:500 drops neck and grips (poles 80 mm).
- **jogger** — teal singlet wedge on `chest` and `torso` with a cream number bib, flared burnt-orange shorts with cone legs, bare cream limbs
  (key-lined), fists, mustard wristbands, white socks, chunky runners on foot and toe, pebble head with a dark crop, fringe and ponytail.
  Same rig as the dancer of chunk 02 but drawn as its own figure. 1:100 drops mouth and number; 1:200 merges fist, sock, bib, face (wristband
  60 mm stays as the accent); 1:500 merges wristbands, shorts legs, ponytail, neck.
- **kneeling-gardener** (1:50, 1:100) — teal shirt wedge on `lumbar` and `torso` with short sleeves, burnt-orange hips and legs, cream sock,
  round dark clogs, bare cream arms with dark glove cuffs and mitts, pebble head with dark hair under a mustard straw hat (dome on a turned
  saucer brim, dark band), teal kidney pad plate, mustard boat trug loft with a hoop handle bar and teal weed almonds, trowel with turned handle
  and cream blade plate. 1:100 drops mouth and hat band, weeds 3 → 2.
- **leaning-person** — boxy burnt-orange hoodie on `lumbar` and `torso` with a hood ellipsoid, pocket and drawstring strokes, teal jeans seat
  and tapered legs, dark sneakers, cream mittens, pebble head with dark hair under a mustard beanie with a teal cuff, dark phone plate on
  `hand-r`, the wall as a cream slab of role `ground` on `wall` (so it follows the wall bones and stays out of the envelope, as the realistic
  wall does) with two course strokes in the side view. 1:100 drops mouth, pocket, drawstrings; 1:200 drops face, hair, cuff, courses (phone
  36 mm); 1:500 drops hood, neck, phone.

## Open issues

- Manifest rows still list only `realistic` for these assets (coordinator's `manifest-styles.py`).
- kneeling-gardener has no 1:200 and 1:500 by design of the asset; nothing to roll out there.
- leaning-person: the wall has role `ground`; the line views of the proof do not outline it (ground pen only draws the ground line there).
- elderly-with-cane: the right mitten is shorter than the left at every scale (see above); finger bones carry nothing, so the grip does not close.
- hiker: the pompom rises 4 cm above the realistic cap (2.3 % of the height) at 1:50 and 1:100.
- jogger: the ponytail reaches 2.5 cm behind the realistic head at rest (7 % of the 0.37 m depth, tolerance 10 %).
- Trowel blade and phone are thin plates; edge-on they print as a line at 1:50.
- Poses and clips were proofed at one pose and one instant each, by numbers; cream limbs on a cream body have no key line in the unlit 3D look.

## Volume-only gardener scales

The gardener has 25 solids at 1:200 and 24 at 1:500. The simplified straw crown and saucer brim form a single turned solid. The kneeler, tapered limbs, clogs, trug and trowel follow their own rig bones. The 1:200 trug keeps a raised bail and 1:500 carries one heap of cuttings. Maximum rest-envelope errors were 1.41% and 0.41%. The kernel validators and AJV passed. The two coarse bodies were rendered and reviewed in the kneeling pose and at 0.6 seconds of the digging clip using `gardener-volume-proof.ts`. Both scales have volume-only eligibility.
