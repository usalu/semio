# 🧾️ Goofy · Chunk 03-humans

Worker `goofy-b`. Five people, each handcrafted at every scale the asset offers (2D `representations` and 3D `volumes`), on the rig of the asset.
`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T2` = this ticket. Method, bench (`b_more.py`) and scale handling as in `🧾️goofy/01-humans.md`.

## Files

| What | Path |
|---|---|
| Renditions | `S/🗂️catalog/👤️humans/{elderly-with-cane, hiker-with-trekking-poles, jogger, kneeling-gardener, leaning-person}/🎭️styles/goofy/🔣️.json` |
| Per-asset scripts (every number literal, all scales) | `T2/🧰️goofy/{elderly-with-cane, hiker-with-trekking-poles, jogger, kneeling-gardener, leaning-person}.py` |
| Bench extra added in this chunk | `Fig.write_body` in `T2/🧰️goofy/b_more.py`: writes the 3D body alone for a scale at which the asset has no drawing |

## Assets

| Asset | What was built (1:50) | Coarser scales |
|---|---|---|
| elderly-with-cane | The rig rests stooped: cream head 0.46 m carried 0.12 m ahead of the hips, cocoa flat cap (low dome and peak), round spectacles (two closed ink ring lofts, cream lens discs, bridge, small pie eyes), cherry nose, smile; grass cardigan as one loft of ten sections along the bent spine with two sunflower buttons, sky trousers, ink hoses, cream gloves, cocoa shoes; cane on its bone: ink hose, cocoa crook sausage, cherry rubber ball that stands on the ground. | 1:100 rings 0.04 m thick, no buttons and bridge; 1:200 cardigan one ellipsoid leaning 13°, no spectacles, crook and rubber ball 0.12 m balls; 1:500 cane one capsule. |
| hiker-with-trekking-poles | Cream head under a cherry bobble hat with cream pompom, sunflower pear jacket, sky trousers, ink hoses, cream gloves, cocoa boots 0.19 m high; grass pack bean (super-ellipse 2.5) with cherry pocket ball and cream bedroll capsule on the pack bone; two poles on their bones: ink hose 1.1 m, cherry grip sausage, cream basket ball. | 1:100 pocket, grips, baskets swollen to 0.08 m; 1:200 no pocket and grips, bedroll and baskets 0.12 m; 1:500 no bedroll and baskets, pompom 0.16 m. |
| jogger | Cream head with a round ink O mouth under a cherry sweatband roll and a cocoa tuft, grass pear singlet (chest bone), sunflower shorts to 0.72 m, sky armband ball on the left upper arm, ink hoses, cream gloves, sky shoes. `lift` 0.962 m. | 1:100 mouth and armband swollen to 0.08 m; 1:200 no mouth and armband, band 0.12 m; 1:500 band dropped under the hair cap. |
| kneeling-gardener | Cream head with cocoa bun under a sunflower straw hat (0.6 m flat ellipsoid brim, dome, cherry ribbon roll), sky pear shirt blended over torso and lumbar bone, cocoa trousers, ink hoses, cream gloves, cherry clogs kept low so that they lie flat under the kneeling figure; trowel on its bone (cherry handle, sky spoon); grass pillow pad (super-ellipse 3) on the pad bone; cocoa tub (stack of six round sections) with a grass weed heap, three ink stalks with sunflower blooms and two lug balls on the trug bone. `lift` 0.377 m. | 1:100 two flowers, no lugs. The asset has **no drawing at 1:200 and 1:500** (`unavailable`): there the rendition has the 3D body only (26 and 21 solids: hat one lens, tub a stack then one ellipsoid, one flower then none). |
| leaning-person | Cream head under a sky slouch beanie (dome leaning back, rolled cuff), cherry pear hoodie blended over torso and lumbar bone with two cream cord balls, cocoa trousers, ink hoses, cream gloves, sunflower shoes, grass phone pebble on the right hand bone; the wall is a cream pillow slab (0.38 by 1.9 by 1.2 m, super-ellipse 3) with role `ground` on the wall bone, as the realistic wall is ground. `lift` 0.9187 m. | 1:100 no cords, phone 0.08 m thick; 1:200 cuff merged into the beanie ball, phone a 0.12 m pebble; 1:500 phone merged into the hand; the wall stays at every scale. |

## Numbers (default pose; `look.ts --check true` after the last change)

| Asset | Scale | Shapes e / f / p | Solids | 3D envelope at rest x / y / z (%) | 2D envelope e / f / p (%) | Silhouette 3D vs 2D e / f / p (%) | Validators |
|---|---|---|---|---|---|---|---|
| elderly-with-cane | 1:50 | 34 / 41 / 31 | 41 | 20.8 / 0.5 / 15.0 | 9.6 / 15.0 / 15.0 | 0.5 / 0.1 / 0.5 | ok |
| elderly-with-cane | 1:100 | 26 / 30 / 23 | 30 | 21.2 / 0.6 / 14.7 | 9.8 / 14.8 / 14.8 | 0.5 / 0.6 / 0.6 | ok |
| elderly-with-cane | 1:200 | 21 / 22 / 20 | 22 | 16.5 / 0.8 / 11.3 | 7.8 / 12.0 / 12.0 | 0.1 / 0.1 / 0.1 | ok |
| elderly-with-cane | 1:500 | 18 / 18 / 18 | 18 | 18.1 / 1.4 / 14.6 | 4.5 / 14.8 / 14.9 | 0.1 / 0.2 / 0.2 | ok |
| hiker-with-trekking-poles | 1:50 | 39 / 40 / 37 | 40 | 1.4 / 3.9 / 1.3 | 13.9 / 3.9 / 13.9 | 0.0 / 0.1 / 0.1 | ok |
| hiker-with-trekking-poles | 1:100 | 31 / 32 / 29 | 32 | 1.6 / 4.0 / 1.9 | 10.5 / 4.0 / 10.5 | 0.0 / 0.8 / 0.8 | ok |
| hiker-with-trekking-poles | 1:200 | 25 / 26 / 24 | 26 | 0.6 / 5.6 / 0.6 | 5.4 / 5.5 / 5.4 | 0.3 / 2.7 / 2.7 | ok |
| hiker-with-trekking-poles | 1:500 | 21 / 21 / 21 | 21 | 1.4 / 7.4 / 4.5 | 7.3 / 7.4 / 6.7 | 0.3 / 0.1 / 0.3 | ok |
| jogger | 1:50 | 31 / 32 / 29 | 32 | 17.9 / 0.3 / 2.1 | 4.7 / 3.1 / 4.7 | 0.2 / 0.1 / 0.2 | ok |
| jogger | 1:100 | 23 / 24 / 21 | 24 | 17.7 / 0.3 / 3.3 | 2.3 / 4.6 / 4.6 | 0.0 / 0.8 / 0.8 | ok |
| jogger | 1:200 | 19 / 20 / 18 | 20 | 16.6 / 0.5 / 3.5 | 2.7 / 9.1 / 9.1 | 0.2 / 1.4 / 1.4 | ok |
| jogger | 1:500 | 17 / 17 / 17 | 17 | 19.4 / 0.5 / 10.0 | 2.8 / 16.8 / 16.8 | 0.1 / 0.1 / 0.1 | ok |
| kneeling-gardener | 1:50 | 45 / 46 / 42 | 46 | 0.0 / 3.1 / 10.0 | 10.2 / 10.3 / 10.0 | 0.0 / 0.0 / 0.0 | ok |
| kneeling-gardener | 1:100 | 33 / 34 / 30 | 34 | 0.1 / 3.1 / 10.0 | 11.0 / 11.5 / 10.0 | 0.1 / 0.1 / 0.0 | ok |
| kneeling-gardener | 1:200 | body only | 26 | 0.1 / 3.2 / 8.5 | no drawing | no drawing | ok |
| kneeling-gardener | 1:500 | body only | 21 | 0.1 / 4.4 / 10.5 | no drawing | no drawing | ok |
| leaning-person | 1:50 | 32 / 35 / 30 | 35 | 7.4 / 1.8 / 3.4 | 19.2 / 4.6 / 19.2 | 0.2 / 0.1 / 0.2 | ok |
| leaning-person | 1:100 | 24 / 25 / 22 | 25 | 7.6 / 2.0 / 4.2 | 19.0 / 6.6 / 19.1 | 0.0 / 0.7 / 0.7 | ok |
| leaning-person | 1:200 | 20 / 21 / 19 | 21 | 9.1 / 2.7 / 3.0 | 15.9 / 8.5 / 15.9 | 0.9 / 0.9 / 0.9 | ok |
| leaning-person | 1:500 | 18 / 18 / 18 | 18 | 9.1 / 2.8 / 9.5 | 15.5 / 13.2 / 15.5 | 0.1 / 0.1 / 0.1 | ok |

Envelope tolerance of the style: 25 %. Close ones: leaning-person 19.2 % in elevation and plan (the 0.39 m deep head leans into the wall; the head
was moved 0.04 m ahead after a first 26.4 %), jogger 19 to 20 % ahead at rest, elderly 20.8 % ahead at rest (head ahead of a slim stooped body).

`T2/🧰️check-styles-all.ts --style goofy --asset <the five, basketball-player>`: renditions 6, scales 22, no rendition problem (only `manifest-styles-mismatch` rows, coordinator).

## Rig: poses and clips looked at

| Asset | Pose (every scale, validators and envelopes) | Clip (picture) | Worst envelope in these states |
|---|---|---|---|
| elderly-with-cane | `resting-on-cane` | `cane-gait` at 0.5 s (1:100) | 16.3 % |
| hiker-with-trekking-poles | `uphill-stride` | `uphill-walk` at 0.5 s (1:200) | 9.8 % |
| jogger | `flight-l` | `run-cycle` at 0.3 s (1:50) | 15.3 % (front, 1:500) |
| kneeling-gardener | `reaching-trug` | `dig-cycle` at 0.8 s (1:100) | 16.7 % (up, 1:500 body) |
| leaning-person | `phone-call` | `push-off` at 1.5 s (1:200) | 12.0 % |

Seen in the pictures: nothing detaches or explodes; the cane stays in the mitten and on the ground, poles in the mittens, trowel in the hand, shirt and
hoodie bend with the back, hat and beanie follow the head, the pad and the tub stay on the ground while the figure moves.

## Change to chunk 01 made here

- basketball-player: a closed loft ring seen face-on is drawn as its filled outline (the drawing unites the hulls, a hole is not kept), which covered the
  ball in the plan and in the front view. The level seam is now drawn in elevation and front only and the cross seam in elevation and plan only (edge-on bars);
  the 3D body is unchanged. Shapes 33 / 34 / 30 at 1:50 and 24 / 25 / 21 at 1:100, validators ok. The spectacles of elderly-with-cane avoid the same by a
  cream lens disc over each ring in the front view.

## Open issues

- **kneeling-gardener at 1:200 and 1:500 is 3D only**, because the realistic asset declares these drawings `unavailable`; nothing to do unless the asset gets them.
- **Kneeling contact**: in `kneeling-weeding` the lowest point is 13 to 20 mm below the ground (the realistic body 11 to 17 mm): the insteps of the clogs
  and the hose shins press into the ground and the pad as the realistic ones do.
- **Leaning head and wall**: in `leaning-shoulder-wall` the back of the head reaches up to 0.10 m into the wall pillow (the realistic head touches it);
  the wall is painted first in every view, so the head covers it.
- **Jogger 1:500, front**: 16.8 % (0.2 m hand balls on swinging arms beside a 0.45 m wide runner).
- Counts at 1:200 and 1:500 stay at 50 to 60 % of 1:50 for the reason given in the report of chunk 01 (one capsule per limb bone).
- No registry change needed. Manifest rows still list only `realistic` (coordinator).
