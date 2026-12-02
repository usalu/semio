# 🧾️ Manga, chunk `02-humans` (worker `manga-c`)

Assets: `👤️humans/cyclist`, `dancer`, `doctor-with-clipboard`, `e-scooter-rider`, `elderly-person-knitting`; scales 1:50, 1:100, 1:200, 1:500 each (2D elevation, front, plan and the 3D body).
Files written: `S/🗂️catalog/👤️humans/<slug>/🎭️styles/manga/🔣️.json` (new). `validRange` is the asset's at every scale.

## How it is built

- Sheets (hand-typed numbers, kept): `T2/🧰️manga/<slug>.py` for the five slugs, serialised by `T2/🧰️manga/author.py` (manga-a). Helpers of this worker: `T2/🧰️manga/c-kit.py`
  (frame changes only: rest-pose metres or bone frame to the bone-local `loft`, paint rank by nearness, shadow plane, ribbon stroke, tube), `c-run.sh` (draft or catalog build + `look.ts`),
  `c-study.ts`, `c-inspect.py`, `c-rest.py` (rig and realistic extents), `c-debug.ts` (drawing items, depths, paint-order cycles), `c-crop.sh`.
- **One figure by construction.** Every mass (trunk, limb segment, shoe, hand, prop member, wheel) is one body typed once and written twice: as a 2D `loft` shape in all three views and as the 3D
  `loft` solid with the same sections. The default poses of this chunk are far from rest (arabesque, riding, reading, sitting), so flat per-view outlines would be right in one pose only.
  Heads keep hand-drawn flat shapes per view (spikes, eyes, glasses, helmet) and a matching 3D head (pointed face loft, hair or helmet mass, cones).
- **Shadow planes** in 2D are a second loft squeezed to one edge of its body (ahead in the elevation, the asset's left in the front), full depth, in the `region` of the body, so body and plane
  read as one silhouette with an intact contour; in 3D they are the corner lofts of the approved adult (`black` or `tone-light`, role `texture`).
- **Strokes** (folds, glints, lapels, stethoscope, buttons, pockets, spokes) are thin bodies lying on the surface (`ribbon`, discs), the same in 2D and 3D.

## Per asset

Shapes are elevation / front / plan. Envelope 2D = worst edge per view against the realistic drawing in the default pose; envelope 3D = worst axis against the realistic body at rest (tolerance 5 %).
Silhouette = 3D body against the manga 2D drawing at rest, worst view.

| Asset | Scale | Shapes | Solids | Envelope 2D (e / f / p) | Envelope 3D (worst axis) | Silhouette |
|---|---|---|---|---|---|---|
| cyclist | 50 | 76 / 82 / 67 | 92 | 1.6 / 1.6 / 1.6 % | 1.7 % | 0.5 % |
| | 100 | 64 / 68 / 60 | 75 | 1.6 / 1.6 / 1.7 % | 1.8 % | 0.4 % |
| | 200 | 44 / 43 / 43 | 48 | 2.0 / 1.6 / 2.0 % | 2.4 % | 0.6 % |
| | 500 | 32 / 31 / 32 | 35 | 1.3 / 1.3 / 1.3 % | 1.5 % | 0.7 % |
| dancer | 50 | 68 / 77 / 52 | 97 | 1.3 / 1.0 / 0.8 % | 1.6 % | 0.1 % |
| | 100 | 46 / 53 / 36 | 62 | 1.4 / 1.1 / 1.1 % | 1.6 % | 0.0 % |
| | 200 | 27 / 27 / 25 | 33 | 1.3 / 1.7 / 1.7 % | 1.7 % | 0.0 % |
| | 500 | 16 / 16 / 16 | 19 | 1.8 / 2.1 / 2.1 % | 2.7 % | 0.9 % |
| doctor-with-clipboard | 50 | 69 / 74 / 52 | 95 | 1.4 / 1.0 / 1.1 % | 1.4 % | 0.2 % |
| | 100 | 39 / 43 / 29 | 53 | 1.4 / 0.9 / 1.0 % | 1.6 % | 0.2 % |
| | 200 | 25 / 25 / 22 | 31 | 1.4 / 0.9 / 0.6 % | 1.7 % | 0.0 % |
| | 500 | 17 / 17 / 17 | 20 | 1.7 / 1.2 / 0.9 % | 2.5 % | 0.5 % |
| e-scooter-rider | 50 | 64 / 68 / 52 | 77 | 0.3 / 0.4 / 2.2 % | 0.6 % | 0.6 % |
| | 100 | 47 / 50 / 42 | 57 | 0.2 / 0.4 / 0.2 % | 0.6 % | 0.6 % |
| | 200 | 32 / 31 / 30 | 36 | 0.2 / 1.6 / 1.6 % | 0.8 % | 0.8 % |
| | 500 | 25 / 24 / 25 | 28 | 0.4 / 2.0 / 2.0 % | 0.8 % | 0.8 % |
| elderly-person-knitting | 50 | 68 / 72 / 45 | 79 | 0.4 / 0.2 / 0.1 % | 0.3 % | 0.0 % |
| | 100 | 47 / 49 / 39 | 58 | 0.3 / 0.1 / 0.0 % | 0.3 % | 0.0 % |
| | 200 | 36 / 36 / 32 | 41 | 0.2 / 2.2 / 0.1 % | 0.3 % | 0.0 % |
| | 500 | 23 / 23 / 23 | 28 | 1.7 / 3.8 / 1.7 % | 1.7 % | 0.4 % |

What was built:

- **cyclist**: white helmet with three black vent slits over a zigzag fringe and a spiky tail, spot-black jacket with white reflective band, hem, cuffs and sleeve glints, 50 % trousers with black
  shadow planes, black fists, white sneakers on black soles; black step-through frame of round tubes at true diameter, saddle wedge, bar with swept grips, cranks, pedal plates, carrier, white
  chainring and headlamp, wheels as black tyre disc, white disc, hub and three bars through the hub (six spokes).
- **dancer**: swept-back black spikes with zigzag highlight over a white headband, large eye, white fitted top with black collar and sleeve hems and 20 % shadow planes, black shorts, bare limbs
  as tapered planes (far limbs 20 % in the elevation), white socks with black rib, black jazz shoes on a split white sole, black armband with white pouch.
- **doctor-with-clipboard**: side-parted black hair, rectangular glasses, long white lab coat (waist, chest, two skirts on the thighs around a black slit) with 20 % shadow planes, black lapel
  strokes, stethoscope, buttons and pocket lines, 50 % chinos with black shadow planes, black shoes on white soles, black clipboard with white sheet and clip, pen, mitten and fist hands.
- **e-scooter-rider**: white helmet with vents over a black ponytail of spikes, 50 % jacket with white reflective band and black shadow planes, black trousers with white clips and knee glints,
  black fists, white sneakers on black soles; scooter of white deck under black grip tape with a black underside, lofted neck, round stem, bar with black grips, black fenders, stays and fork
  blades, wheels as tyre, white rim and hub discs.
- **elderly-person-knitting**: white hair in spiky tufts with a bun, round glasses over smiling closed eyes, wrinkle, 50 % cardigan with black shadow planes over a white collar, black trousers
  and shoes with white glints, flat hands with thumbs, black needles, 20 % knitting slab and yarn ball with strokes; bench of white seat, three slats, posts, legs and rails with a black shadow
  plane under every plank, black stretchers and tie.

Scale reduction follows `🎚️manga-scale-rules.md`: sections 4 → 3 → 2, hair cones 21 → 10 → 5 → 3 (dancer), eyes inset with glint → wedge with one glint → one black band → none, tone planes
only at 1:50 to 1:200 (50 % jackets, cardigan and trousers turn spot black at 1:500), strokes and glints only at 1:50 (one stroke at 1:100), slender members (tubes, needles, board, stem) at
their true section and never thickened.

## Checks

- `look.ts` on the catalog files: style schema (ajv) ok and `validateRendition` with **0 issues** for all five renditions at all four scales (bones, swatches, materials, kernel volume
  validators, 2D and 3D envelope).
- Looked at the contact sheets of every asset at 1:50 and at the smaller scales (elevation, front, plan, three axonometric cameras) and iterated: contour under shadow planes, plan hair over
  the face, sock and paper paint order, head order in the front view of the riders, reflective band order.
- Rig: dancer `first-position` and clip `pirouette` @0.6 s, doctor clip `look-up-and-talk` @1 s, e-scooter-rider `kicking-off`, cyclist clip `dismount` @1.5 s (1:100), elder `standing`:
  nothing detaches, limbs pass in front of and behind the trunk correctly.

## Findings for the other manga workers

1. **Paint order needs depth-true shapes.** `depthOrder` flips a pair only when the earlier shape was not nearer at rest; a shape whose `z` is higher than its true rest depth (a strip ranked
   on its body, a flat front detail with a manual `z`, a fold on a forearm) closes cycles with the trunk and the limb is then painted behind the trunk in the pose (the doctor's forearms and
   clipboard vanished behind the coat). Rank every shape by its own nearest point, make shadow planes as deep as their body, put strokes on the surface as thin bodies, and keep manual `z`
   only for head flats (top of the front view).
2. A shadow strip painted over a body hides the body's contour (hidden-line removal); in the `region` of its body and 1 mm proud of the edge it becomes the contour instead.
3. Same-bone shapes never flip: draw the paper of the clipboard only in the views that see its face.

## Open issues

1. Head flats in the front view are painted over everything (manual top `z`): a hand raised in front of the face would be hidden. In the elevation the doctor's stethoscope stroke and chest
   piece are flat shapes with `z` above the near arm.
2. In the elevation the bench (its right end is nearest) is painted over the sitter's hip, as it is in space; the realistic drawing may read differently.
3. Tone planes of trunk shadows at 1:200 are narrower than the 1.2 mm rule of the scale rules in the elevation (trunk depth 0.26 m); they are half the trunk wide.
4. Wheel rim discs are 2 mm wider than the tyre on each side so they show in the elevation and in 3D; in the front view that is a hairline beside the tyre.
5. The axonometric preview draws every crease of the corner shadow lofts with the body pen, so limbs look heavier there than with the `unlit` hull look.
6. Manifest rows of the five assets need `manga` in `styles` (coordinator); no registry change is needed.
