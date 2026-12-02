# 🧾️ Goofy Chunk 02-humans (worker goofy-c)

Five assets, each handcrafted at 1:50, 1:100, 1:200 and 1:500 with 2D `representations` and 3D `volumes` in
`S/🗂️catalog/👤️humans/<slug>/🎭️styles/goofy/🔣️.json` (S = `🎓️teaching/🏛️architecture/🧍️staffage`).

## Method

- One script of literal numbers per asset: `T2/🧰️goofy/<slug>.py` (cyclist, dancer, doctor-with-clipboard, e-scooter-rider, elderly-person-knitting).
- Bench `T2/🧰️goofy/c_kit.py` (extends `board.py` of goofy-a): these figures move far from their rest pose (arabesque, pedalling, sitting,
  raised forearms), where a flat ellipse on a lifted limb is seen edge-on. So every part is typed once as a round body in space (stack of round
  sections, ball, hose, bent hose, fat disc) and stands as that solid in `volumes[scale]` and as one `loft` shape in the three views. The drawing
  is the projection of the body in every pose and clip instant; the paint order per view is far to near from the place of the part at rest, with
  hand-set offsets (upper arms under the head, helmet and hair over it, hands over the lap).
- Tools: `sh T2/🧰️goofy/c-sheet.sh <slug> "<scales>" [--pose id | --clip id --t s]` (build, `b-look.ts look`, one stacked picture),
  `sh T2/🧰️goofy/c-table.sh <slug>…` (the numbers below).
- Nothing is derived from the realistic geometry or another style; no box, no extrude; super-ellipse exponent at most 3 (planks, clipboard, deck).

## Assets

| Asset | What was built |
|---|---|
| cyclist | Cream bobble head, sunflower helmet (dome, rolled rim, peak), cocoa ponytail, pie eyes, cherry nose, smile; cherry jacket pear with two buttons (torso), sky shorts (pelvis), ink hoses, cream gloves, sunflower shoes. Bicycle of grass hoses (head tube, two fork legs, swooping down tube, seat tube, chain and seat stays), ink handlebar, cocoa saddle, sunflower carrier and headlamp; ink oval tyres and cream wheel discs on the frame bone (the oval stays on the ground), sunflower hubs and three ink nuts on the wheel bones (they turn), ink cranks with sunflower chainring, cocoa pedals on the pedal bones. |
| dancer | Cream bobble head, sunflower headband, cocoa hair bowl and bun, face; cherry leotard pear (chest), sky shorts (pelvis), ink hoses bowed outwards, cream gloves, sunflower slippers on the foot bones. |
| doctor-with-clipboard | Cream bobble head, cocoa hair bowl with quiff, face; cream bell coat in two swells (torso, pelvis) with three cherry buttons, sky stethoscope hoses with sunflower chest piece, ink hoses, cream gloves, cocoa shoes; sunflower clipboard with cream paper and cherry clip on the clipboard bone, cherry crayon in the left hand. |
| e-scooter-rider | Cream bobble head, cherry helmet (dome, rim), cocoa ponytail, face; sky jacket pear with zip bump, sunflower shorts, ink hoses, cream gloves, cherry shoes. Scooter: grass deck, neck, fork with two legs, stem, ink handlebar, ink oval tyres on fork and deck, sunflower hubs on the wheel bones. |
| elderly-person-knitting | Cream bobble head with cream (white) hair bowl and bun, sky glasses discs under pie eyes, nose, smile; grass cardigan pear with two sunflower buttons, sky trouser ball, ink hoses, cream gloves, cocoa shoes; sky needles with cherry knobs on the needle bones, cherry knitting pad on the work bone, cherry ball of wool on its bone; cocoa bench: rounded seat plank (seat bone), three rounded back slats (backrest bone), bent posts, front legs and stretchers (frame bones). |

Generalisation follows `🎚️goofy-scale-rules.md`: 1:100 drops smile, buttons, cuffs, fingers (mitten with thumb), merges paired tubes; 1:200 turns
head, garments, hands and shoes into balls, keeps swollen nose and eye dots, drops stethoscope, pen, lenses, carrier, lamp, chainring, hubs' nuts;
1:500 keeps head, hair or helmet, nose, two garment balls (doctor: one coat egg), hoses × 1.5, ball hands and shoes, and the prop as one blob
(clipboard cushion, knitting and wool balls, wheels with cream discs, scooter). Decisions `{en,de}` are written at every scale (same text for the
drawing and the body, since they are one figure).

## Numbers

Shapes per view = solids (every part is one solid and one loft shape in each view). Envelope: 3D body at rest against the realistic body of the same
scale, x / y / z (tolerance 25 %). 2D: styled box against the realistic box in the default pose, elevation / front / plan. Silhouette: 3D against 2D
of the same scale, elevation / front / plan. `validateRendition` and the kernel body validators: ok for all 20.

| Asset | Scale | Shapes per view = solids | 3D envelope rest % | 2D vs realistic % | Silhouette % |
|---|---|---|---|---|---|
| cyclist | 50 | 67 | 1.0 / 0.6 / 0.7 | 0.9 / 4.0 / 4.0 | 0.1 / 0.1 / 0.1 |
| cyclist | 100 | 51 | 1.1 / 0.6 / 0.7 | 0.9 / 4.8 / 4.9 | 0.2 / 0.1 / 0.2 |
| cyclist | 200 | 34 | 1.6 / 0.4 / 0.7 | 1.2 / 6.6 / 6.6 | 0.4 / 0.1 / 0.4 |
| cyclist | 500 | 30 | 0.4 / 1.2 / 1.8 | 1.2 / 9.3 / 8.3 | 0.0 / 0.0 / 0.0 |
| dancer | 50 | 32 | 20.7 / 0.8 / 11.2 | 2.5 / 7.6 / 7.4 | 0.1 / 0.1 / 0.1 |
| dancer | 100 | 23 | 19.9 / 1.2 / 12.2 | 2.7 / 8.0 / 8.0 | 0.1 / 0.1 / 0.1 |
| dancer | 200 | 21 | 19.9 / 1.8 / 15.5 | 3.0 / 8.9 / 8.9 | 0.1 / 0.1 / 0.1 |
| dancer | 500 | 17 | 21.6 / 0.8 / 19.9 | 1.5 / 10.1 / 10.2 | 0.1 / 0.1 / 0.1 |
| doctor-with-clipboard | 50 | 41 | 12.7 / 1.9 / 1.7 | 13.4 / 2.7 / 14.7 | 0.2 / 0.1 / 0.2 |
| doctor-with-clipboard | 100 | 28 | 12.1 / 1.2 / 2.5 | 13.4 / 2.7 / 14.6 | 0.0 / 0.0 / 0.0 |
| doctor-with-clipboard | 200 | 20 | 13.5 / 1.2 / 4.8 | 9.2 / 5.2 / 10.4 | 0.1 / 0.0 / 0.1 |
| doctor-with-clipboard | 500 | 17 | 14.6 / 1.2 / 8.5 | 9.2 / 8.5 / 10.4 | 0.6 / 0.0 / 0.6 |
| e-scooter-rider | 50 | 44 | 0.7 / 0.5 / 8.3 | 0.8 / 7.8 / 10.3 | 0.2 / 0.4 / 0.4 |
| e-scooter-rider | 100 | 32 | 0.9 / 0.5 / 10.1 | 0.9 / 9.0 / 9.0 | 0.3 / 0.2 / 0.3 |
| e-scooter-rider | 200 | 25 | 1.3 / 0.3 / 12.8 | 1.3 / 11.7 / 11.7 | 0.1 / 0.1 / 0.0 |
| e-scooter-rider | 500 | 23 | 2.5 / 1.1 / 17.3 | 2.6 / 15.4 / 15.4 | 0.1 / 0.1 / 0.0 |
| elderly-person-knitting | 50 | 51 | 3.3 / 5.0 / 0.0 | 3.9 / 3.9 / 3.3 | 0.0 / 0.0 / 0.0 |
| elderly-person-knitting | 100 | 36 | 3.4 / 5.7 / 0.0 | 4.5 / 4.5 / 3.4 | 0.0 / 0.0 / 0.0 |
| elderly-person-knitting | 200 | 28 | 4.1 / 7.3 / 0.0 | 5.9 / 5.9 / 3.7 | 0.4 / 0.0 / 0.4 |
| elderly-person-knitting | 500 | 25 | 3.7 / 1.6 / 0.2 | 3.4 / 1.9 / 3.4 | 0.4 / 0.3 / 0.4 |

## Rig check (1:50, validators ok, looked at)

| Asset | Pose | Clip instant | Largest 3D envelope deviation seen |
|---|---|---|---|
| cyclist | `dismounted-astride` | `pedal-cycle` 1.3 s | 3.9 % |
| dancer | `passe-releve` | `pirouette` 1.4 s | 14.1 % |
| doctor-with-clipboard | `talking-to-patient` | `read-and-note` 4 s | 14.8 % |
| e-scooter-rider | `kicking-off` | `kick-start` 1.6 s | 7.4 % |
| elderly-person-knitting | `standing` | `check-and-fetch-yarn` 3.5 s | 3.2 % |

Nothing detaches: feet follow the pedals, hubs and nuts turn, the kicking foot leaves the deck, the clipboard follows the hand, needles and
knitting follow the hands, the grandmother leaves the bench. Looked at: every asset at 1:50 and 1:200 in the default pose, doctor and dancer also
at 1:100 and 1:500. Poses and clips were checked at 1:50 only; the coarser scales use the same bones, and only the default pose was measured there.

## Open issues

- Registry pens are 0.18 / 0.16 / 0.14 mm at 1:100 / 1:200 / 1:500, thicker than the table in `🎚️goofy-scale-rules.md` (0.16 / 0.12 / 0.08). With
  the 0.35 mm contour at 1:500 the figures are mostly ink with small colour dots, and the green tubes of bicycle and scooter read as ink from 1:200.
  The parts were swollen as far as the proportions allow; thinner coarse pens in the registry would show more colour. No registry change was made.
- Not looked at as a picture: cyclist, e-scooter-rider and elderly-person-knitting at 1:100 and 1:500 (validated and measured only).
- 2D shapes are lofts at every scale (not flat ellipses from 1:200 on as the scale rules suggest), because these assets pose far from rest.
- Stacks with few sections are slightly faceted in very large previews (not at print size).
- In the default pose the doctor's gloves, clipboard and crayon cover the mouth in the front view (the big head reaches down to the hands).
- e-scooter `kicking-off`: the fat shoe reaches 0.036 m lower than the realistic one below the ground line.
- Dancer rest envelope ahead is 20 to 22 % (bobble head and bun on a 0.37 m deep body); inside the tolerance with little margin.
- The doctor's finger bones and all toe bones carry nothing (mitten on the hand bone, shoe on the foot bone).
- Manifest rows of the five assets still list only `realistic` (`manifest-styles-mismatch` until the coordinator synchronises the manifest).
