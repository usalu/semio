# 🧾️ Aquarell, chunk `02-humans` (worker `aquarell-c`)

Five new renditions `S/🗂️catalog/👤️humans/<slug>/🎭️styles/aquarell/🔣️.json` (S = `🎓️teaching/🏛️architecture/🧍️staffage`), each with
`representations` and `volumes` at 1:50, 1:100, 1:200 and 1:500: `cyclist`, `dancer`, `doctor-with-clipboard`, `e-scooter-rider`,
`elderly-person-knitting`. `validRange` is the asset's at every scale. Nothing else in the catalog was touched.

## How it was made

One sheet per asset, `T2/🧰️aquarell/<slug>.py`, with every number placed by hand in the frame of its bone and one function per scale
(`python3 <slug>.py [50 100 200 500]` rewrites those scales). The sheets use the shared `board.py` through my small kit `c_kit.py`:
a placed soft body (sections along a bone), brush line (points with two half extents) or round slice is laid into the three views as a
`loft` shape and into the body as a `loft` solid from the same placed numbers, so the drawing and the model are one figure by construction.
These five figures do not rest in the pose they are shown in (riding, dancing, sitting), so nothing is drawn in rest-pose paper coordinates
except wheel rings and ground strokes. Second washes are `texture` bodies; in the model they are moved out of the first wash by a hand-chosen
amount (`proud`) so they show from every side. Looked at with `c-look.ts` (a copy of `👀️look-b.ts` with `--only` and `--tall`) and `look.ts`.

Each figure is its own drawing (own sections, own palette): no geometry is shared between the cyclist and the e-scooter rider although their
rigs are siblings.

## Per asset

Counts are 2D shapes elevation / front / plan (ground stroke included), then solids. Envelope = styled body against the realistic body of
the same scale at rest, lateral / up / ahead (tolerance 8 %). Silhouette = 3D against the 2D of the same scale in the default pose,
elevation / front / plan (limit 5 %). `validateRendition` (with the proposed pens patched in): 0 issues for all five at every scale.

### cyclist

Rider in a pale alizarin softshell (alizarin second wash, `shadow-blue` glaze), neutral-tint trousers, burnt-sienna gloves, paper sneakers,
ochre helmet, sepia ponytail (on the neck bone, so it does not glaze through the face). City bicycle: every tube one ultramarine brush line,
pale ultramarine fender arcs, neutral-tint tyre rings with pooled sepia core, graphite spokes, paper hubs, sienna saddle, ochre lamp.

| Scale | 2D | Solids | Envelope | Silhouette | What it is |
|---|---|---|---|---|---|
| 1:50 | 88 / 75 / 62 | 78 | 1.3 / 0.7 / 0.3 % | 0.1 / 0.0 / 0.0 % | one soft body per limb segment with shade spindles, face, 5-stroke frame, stays, fork, carrier, chain guard, cranks and pedals, 6 spokes per wheel |
| 1:100 | 54 / 51 / 44 | 52 | 1.1 / 0.7 / 0.8 % | 0.1 / 0.0 / 0.0 % | 3-section bodies, shades on torso, thighs, shanks; stays, fork, carrier legs merged to one stroke each; 2 spokes; face two dots |
| 1:200 | 33 / 31 / 29 | 32 | 0.9 / 0.7 / 2.3 % | 0.4 / 0.1 / 0.4 % | one body per mass, one wash down torso and near leg; bicycle 4 strokes of 60 mm, rings, saddle, carrier, lamp dot |
| 1:500 | 15 / 15 / 15 | 14 | 3.4 / 0.0 / 1.3 % | 0.2 / 0.0 / 0.0 % | torso wash running into the arms, drop, 2 strokes per leg, head and helmet; 3 frame strokes, 2 fat rings |

Checked: pose `dismounted-astride` (1:50), clip `pedal-cycle` 0.4 s (1:200): validators ok, envelope inside, nothing detaches.

### dancer

Bare limbs in pale burnt sienna with sienna spindles, pale ultramarine shirt (three bodies along the spine), neutral-tint shorts with sepia
pool, alizarin headband and armband, sienna shoes (two bodies, so demi-pointe bends) over paper socks, sepia hair.

| Scale | 2D | Solids | Envelope | Silhouette | What it is |
|---|---|---|---|---|---|
| 1:50 | 49 / 49 / 35 | 49 | 0.6 / 0.1 / 0.9 % | 0.0 / 0.0 / 0.0 % | full figure with face, shades on every bare segment, collar, fold, seam and knee strokes |
| 1:100 | 35 / 35 / 29 | 34 | 0.7 / 0.1 / 0.8 % | 0.1 / 0.1 / 0.0 % | socks and hem merged, shades on thighs, shanks and chest, cool touch at the waist, two graphite strokes |
| 1:200 | 23 / 22 / 21 | 22 | 0.4 / 0.0 / 0.8 % | 0.1 / 0.1 / 0.0 % | shirt one body, hand into forearm, sleeve into upper arm, one wash on chest and standing leg, two alizarin accents |
| 1:500 | 16 / 15 / 16 | 15 | 1.3 / 0.0 / 0.9 % | 0.1 / 0.1 / 0.1 % | shirt, shorts, drop, two strokes per arm and leg (the arabesque needs them), shoe dabs, head, hair |

Checked: pose `passe-releve` (1:100): ok. Ground stroke: side elevation and plan only. The standing foot turns out and tips in the poses, so a
stroke on its bone tilts in the front view; the plan puddle is a ring about the toe so the turn-out does not show. The rig has no fixed bone.

### doctor-with-clipboard

Lab coat as bare `paper` inside the pencil (chest, waist, two skirt halves on the thighs, sleeves, collar) with pale neutral-tint second
washes and one `shadow-blue` glaze near the hem; ochre chinos, sepia shoes and hair, pale ultramarine shirt in the opening, neutral-tint
stethoscope stroke, burnt-sienna clipboard on its own bone with paper sheet and clip, graphite pen.

| Scale | 2D | Solids | Envelope | Silhouette | What it is |
|---|---|---|---|---|---|
| 1:50 | 41 / 48 / 26 | 46 | 0.3 / 0.0 / 0.1 % | 0.3 / 0.1 / 0.3 % | full figure, lapels, pockets, buttons, seams in graphite, chest piece |
| 1:100 | 31 / 34 / 24 | 30 | 0.3 / 0.1 / 0.5 % | 0.0 / 0.1 / 0.0 % | no thighs under the skirt, shade on chest and skirt, stethoscope 30 mm, face two dots, lapels, front edge, pen |
| 1:200 | 21 / 21 / 18 | 20 | 0.3 / 0.1 / 0.3 % | 0.0 / 0.2 / 0.0 % | coat one body plus skirt halves, hand into forearm, one grey wash, shirt touch, clipboard with sheet as the one light |
| 1:500 | 14 / 14 / 14 | 13 | 0.8 / 0.2 / 1.4 % | 0.0 / 0.0 / 0.0 % | one coat wash from collar to hem, two strokes per arm, leg strokes on shoe dabs, drop, head, hair, clipboard touch |

Checked: clip `look-up-and-talk` 1.2 s (1:50): ok. The thigh bodies exist in the 1:50 model only (hidden by the skirt; not drawn, because
shapes of one bone glaze through each other).

### e-scooter-rider

Rider in a pale sap-green hooded jacket (sap-green second wash, cool glaze, dark hood roll), ultramarine trousers, sepia gloves, paper
sneakers, pale alizarin helmet with a red touch. Scooter: pale neutral-tint deck with sepia mat, neutral-tint neck, steerer, stem and bar,
tyre rings with pale rims and paper hubs, pale fender arcs, ochre headlight, alizarin tail light.

| Scale | 2D | Solids | Envelope | Silhouette | What it is |
|---|---|---|---|---|---|
| 1:50 | 63 / 62 / 50 | 60 | 0.4 / 0.7 / 0.6 % | 0.1 / 0.0 / 0.1 % | full figure with face and shades, scooter member by member |
| 1:100 | 42 / 44 / 37 | 41 | 0.3 / 0.7 / 1.4 % | 0.1 / 0.1 / 0.0 % | shades on torso, thighs, shanks; fork and stays one stroke each, grips into the bar |
| 1:200 | 25 / 25 / 23 | 24 | 0.3 / 0.7 / 0.0 % | 0.2 / 0.1 / 0.1 % | one body per mass, deck, neck, stem, bar at 60 mm, thick rings |
| 1:500 | 14 / 14 / 14 | 13 | 3.0 / 0.1 / 0.0 % | 0.0 / 0.0 / 0.0 % | torso wash into the arms, drop, leg strokes, head, helmet; deck stroke, stem stroke, two wheel discs |

Checked: pose `kicking-off` (1:100): ok.

### elderly-person-knitting

Knitter in a pale alizarin cardigan (alizarin second wash, cool glaze in the lap, dark collar), neutral-tint trousers, sepia shoes, grey
(`neutral-tint-pale`) hair with bun, graphite glasses; bench of pale burnt-sienna pillow boards on burnt-sienna frame strokes; ochre yarn
ball, pale ochre work, graphite needles on their own bones. Ground stroke on the fixed `ground` bone in all three views.

| Scale | 2D | Solids | Envelope | Silhouette | What it is |
|---|---|---|---|---|---|
| 1:50 | 60 / 64 / 47 | 58 | 0.0 / 0.2 / 1.0 % | 0.0 / 0.0 / 0.0 % | 4 seat and 3 back slats, post, leg, rail, stretcher per frame, tie; full figure with face and glasses |
| 1:100 | 40 / 42 / 37 | 40 | 0.0 / 0.2 / 0.9 % | 0.0 / 0.0 / 0.0 % | 2 + 2 boards, no stretchers; shades on chest and shanks, face two dots, needles and button line |
| 1:200 | 26 / 26 / 24 | 25 | 0.0 / 0.2 / 1.2 % | 0.0 / 0.0 / 0.0 % | one seat and one back board, post and leg per frame; cardigan one body, yarn dot |
| 1:500 | 16 / 16 / 16 | 15 | 0.0 / 0.4 / 3.0 % | 0.0 / 0.0 / 0.0 % | seat wash, back wash, two end touches; trunk wash into the arms, drop, leg strokes, shoe dabs, head, hair |

Checked: pose `standing` (1:50), clip `stand-up` 1.5 s (1:200): ok.

## Open issues

- **Shape counts at 1:200 and 1:500 are above the "typical" numbers of the scale rules** (20 to 33 and 14 to 16 per view instead of 4 to 18
  and 2 to 6). Each asset is a figure plus a machine or a bench, and I kept upper and lower limb as two bodies down to 1:500 where the pose is
  the subject (pedalling, arabesque, standing up), so the clips still animate. They are always fewer than the realistic drawing of the scale.
- **Arms on the torso bone at 1:500** (cyclist, e-scooter rider, knitter): one flat body from the shoulders to the bar or the lap. It is
  right in the riding and sitting poses and does not follow the arms in others (`dismounted-astride`, `reaching-for-yarn`). The doctor and the
  dancer keep real arm strokes (a torso-bound arm body broke the rest envelope of the doctor: 28.8 % ahead).
- **Minimum widths**: strokes are 30 / 60 / 100 to 150 mm at 1:100 / 1:200 / 1:500; legs and frames at 1:500 are 100 to 150 mm, a little
  under the 150 mm of the rules where 150 mm made club legs.
- **Paper over a wash of the same bone is not opaque**: the clipboard sheet glazes over the sienna board and reads pale sienna, not white.
- **Wheels**: 2D tyres are rings on the wheel bones (they turn), the pooled sepia cores sit on the frame bone (they do not).
- **Front ground stroke of the dancer** is missing (see above).
- **Sneakers and shoes ride on the toe bone** as in the approved adult; a pose that rolls the foot keeps the shoe flat.
- **Plan puddle of the bench** has a loose tail at the front right corner; a matter of taste.
- Dark views, line views and the real `look` of the 3D were not looked at; only light-solid.

## Registry change needed

`S/🗂️catalog/🎭️styles/aquarell/🔣️.json` still has pens for `"50"` only: without the pens proposed in `🎚️aquarell-scale-rules.md`,
`validateRendition` raises `style-range-invalid` for 1:100, 1:200 and 1:500 of these five files (checked with the pens patched in memory).
No other registry change is needed: every swatch used exists.

## Files

- Renditions: `S/🗂️catalog/👤️humans/{cyclist,dancer,doctor-with-clipboard,e-scooter-rider,elderly-person-knitting}/🎭️styles/aquarell/🔣️.json`
- Sheets: `T2/🧰️aquarell/{cyclist,dancer,doctor-with-clipboard,e-scooter-rider,elderly-person-knitting}.py`
- Tools: `T2/🧰️aquarell/c_kit.py`, `T2/🧰️aquarell/c-look.ts`, `T2/🧰️aquarell/🔎️inspect-c.py`
