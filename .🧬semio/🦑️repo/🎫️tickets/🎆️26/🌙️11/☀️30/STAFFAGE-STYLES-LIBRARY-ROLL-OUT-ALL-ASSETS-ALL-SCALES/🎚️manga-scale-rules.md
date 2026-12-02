# 🎚️ Manga: Scale Rules

Author: worker `manga-a` (chunk `00-approval`). Binding for every manga rendition at 1:50, 1:100, 1:200, 1:500.
`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T1` = the approval ticket, `T2` = this ticket.

## The hand that never changes

1. **Four inks only**: `black` (tone 0.04), `tone-dark` (0.5), `tone-light` (0.8), `white` (1.0). `tone` of a shape or solid is always that number.
2. **Light from the upper left of the paper in every view.** In elevation and front the right and the under sides are in shadow; in plan the side
   towards +x (ahead) and towards -y (the right-hand side of the asset, drawn at the bottom) is in shadow. In 3D the shadow faces are **+x (ahead) and +z (left)**,
   exactly the faces the elevation and the front drawing shade.
3. **One shadow rule**: a face turned away from the light is a hard plane with a straight or zigzag edge, never a gradient. Spot `black` on objects, hair, glass,
   dark cloth, bark, tyres; `tone-light` on white cloth, fur, car paint, foliage; `tone-dark` only for a second, deeper plane or a dark local colour (jeans).
4. **Line**: the contour is the `body` pen on closed white or toned shapes. Everything drawn *inside* a form (fold, glint, stripe, shadow plane) is a **filled
   shape of role `texture`**, which the manga paint leaves without a key line; a pen stroke is a tapered filled sliver (`K` helper), never an open polyline.
5. **Crisp**: polygons with sharp corners, cusps and spikes. Curves only where the thing is round (wheels, heads, crowns), and then with cusps between the bumps.
6. **People**: spiky spot-black hair mass, large eyes, nose a point, folds as single tapered strokes. **Plants**: scalloped masses with sharp cusps, black
   underside. **Animals**: tufts and ruffs as spikes. **Objects and vehicles**: white light plane, black shadow plane, black glass with a white diagonal glint.

## What changes per scale

Paper sizes: 1 m is 20 / 10 / 5 / 2 mm. A manga drawing gets *bolder* when it gets smaller: fewer shapes, bigger blacks, no hairlines.

| | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|
| validRange | the asset's (20–75) | the asset's (75–150) | the asset's (150–350) | the asset's (350–1000) |
| Smallest drawn feature (real) | 10 mm | 20 mm | 40 mm | 100 mm |
| 2D shapes vs. 1:50 | 100 % | 45–60 % | 20–30 % | 8–15 % (3–12 shapes per view) |
| 3D solids vs. 1:50 | 100 % | 45–60 % | 20–30 % | 8–20 % (4–20 solids) |
| Inks | all four | all four | all four, `tone-dark` only as a local colour | `black`, `white`, one tone per asset |
| Tapered strokes (`K`) | free | at most 1–2 per mass, peak ≥ 20 mm real | at most 1–3 per asset, peak ≥ 40 mm, only the stroke that *is* the asset (car glint, cat tail ring) | none |
| Shadow planes | every mass, with notches | every mass, plain edge, one zigzag allowed per asset | one per main mass (torso+legs, crown, body shell, mast) | one for the whole asset, or the local black (hair, glass, tyres) carries it |
| Screentone | 20 % and 50 % | 20 % and 50 % | one tone plane per asset, wider than 1.2 mm on paper (240 mm real) | only if the plane is wider than 1.2 mm on paper (600 mm real): car body, tree crown; otherwise black or white |
| Glints (white on black) | free | one per black glass or eye | one per asset (windscreen), eyes lose theirs | none |
| Hatch (`kake`, `kakeami`) | allowed | allowed on planes wider than 3 mm on paper | none | none |
| `penMm` overrides | as authored | only to thin an asset shorter than 10 mm on paper | none | none |

### People (the proportion rule holds at every scale: eye band at 45 % of the face height, hair mass 12 % larger than the skull, 7.4 heads tall as measured)

- **1:100**: hair of 6–8 big spikes (instead of 18) with one white highlight zigzag; eye a black wedge with lash and one glint; nose point kept; mouth
  dropped; one fold per sleeve and per knee; hands a mitten (palm + fingers as one wedge) with a separate thumb; cuffs and hem as black bands; shoes black
  with white sole. Fingers follow the finger bones only when the realistic 1:100 draws them; bind the mitten to `hand` with the fingers on `middle-proximal`.
- **1:200**: hair of 4–5 spikes, no highlight; the eye is one black dash across the face (it reads as the manga eye band); no nose; torso white with one
  20 % shadow plane; jeans 50 % with no stroke; hand one white wedge on `hand`; shoe one black wedge. Bones as the realistic 1:200 (no fingers, `toe` when it uses it).
- **1:500**: the figure is a sign: black spiky hair cap (3 spikes) on a white face wedge, white torso, black legs (the jeans turn spot black, tone would be
  3 dots wide), white hands merged into the forearm, black feet. No face detail. The spikes of the hair stay: that is what makes the dot a manga head.

### Vegetation

- **1:100**: one scalloped mass per foliage bone, half as many bumps as at 1:50, 20 % tone on the turned-away side, black underside as one jagged band per
  mass, 5–8 black fruit dots without glint; trunk white with one black shadow plane, two bark strokes.
- **1:200**: crown of the foliage bones the realistic 1:200 keeps, each one a scallop of 5–7 bumps; one 20 % plane across the right half of the crown; one
  black underside; trunk white with a black right half; limbs black where they show; 3 fruit dots or none.
- **1:500**: one closed crown with 8–12 cusps bound as the realistic 1:500 binds it (one or two bones), white with one 20 % plane on the right third and a
  black scalloped underside; trunk a black wedge. No fruit.

### Animals

- **1:100**: masses of the 1:50 drawing with merged toes; ruff, cheek tuft and forehead tuft kept as 2–3 spikes each; eye black with one glint; coat marks
  as 3–4 tapered blacks; belly tone 20 %.
- **1:200**: the silhouette with pricked ears, one chest spike, tail; one black mark per mass (tail tip, back stripe), eye a black dot, far-side legs 50 % tone
  (2D only, a depth cue).
- **1:500**: only where the realistic asset has a 1:500 representation (a rendition never offers a scale the asset does not have): white silhouette, black ear
  tips and tail tip.

### Furniture, objects, vehicles

- **1:100**: every member the realistic 1:100 keeps; one black shadow band per member on the right/under side; glass black with one glint per pane; wheels
  black tyre, white rim, black hub, 5 blades merged into a 5-point star; grain and seams dropped except one accent stroke.
- **1:200**: members thinner than 40 mm are solid black strokes at true width (a white tube with a contour would close up); slabs white with a black edge
  face; glass one black band with one glint; wheels black disc with a white hub dot; lamps and handles dropped.
- **1:500**: the sign: white light plane + black shadow plane per body, black glass band, black wheels, members as black strokes at true width (never thickened).

## 3D at every scale (look: `unlit`, ink hull)

- The body at scale *n* is the 2D drawing of scale *n* as a solid: same parts, same swatches, silhouettes within 5 % (aim ≤ 3 %).
- **Shading is geometry.** A shadow plane is its own solid in `black` / `tone-light`, standing proud of the lit solid on the +x and +z faces:
  1:50 1–6 mm, 1:100 3–8 mm, 1:200 6–15 mm, 1:500 15–30 mm (it must survive the hull outline and z-fighting at that size). Flag such solids
  `"texture": true` with role `texture` like the approved ones.
- **Feature floor** as the realistic bodies: 15 mm at 1:100, 30 mm at 1:200, 75 mm at 1:500; slender members (tubes, tails, legs, struts) stay at their true
  section and are never thickened; parts below the floor are merged or dropped, exactly the ones the 2D of that scale dropped.
- **Kinds**: boxy lofts (superellipse exponent 3–16), extrudes of hand-typed outlines, frusta with 6–8 sides at 1:50/1:100 and 4–6 sides at 1:200/1:500;
  spikes are capsules with one radius 0. Fewer sections per loft the smaller the scale (5 → 4 → 3 → 2–3).
- **Hair and crowns** keep their spikes and cusps at every scale, only fewer and larger (hair cones 24 → 9 → 5 → 3; crown lobes 29 → 14 → 8 → 4–5).
- **Eyes**: inset black ellipsoids with glint (1:50, 1:100), one black band solid across the face (1:200), none (1:500).
- **Rig**: bind to the bones the realistic body of that scale uses; a solid over a joint gets `weights`. Ground contacts on y = 0.
- **Envelope**: tolerance 0.05 per axis against the realistic body *of the same scale* at rest (the realistic bodies differ slightly per scale: measure, do not assume).

## Registry pens (APPLIED: the registry carries exactly these pens for 50/100/200/500; validate with the real registry, no in-memory patch) (coordinator)


`S/🗂️catalog/🎭️styles/manga/🔣️.json` has pens for `"50"` only; `validateRendition` raises `style-range-invalid` ("no pens for 1:100") until these are added:

```json
"pens": {
  "50":  {"body": 0.2,  "detail": 0.09, "texture": 0.04, "glazing": 0.09, "ground": 0.2},
  "100": {"body": 0.18, "detail": 0.08, "texture": 0.04, "glazing": 0.08, "ground": 0.18},
  "200": {"body": 0.15, "detail": 0.07, "texture": 0.04, "glazing": 0.07, "ground": 0.15},
  "500": {"body": 0.12, "detail": 0.06, "texture": 0.04, "glazing": 0.06, "ground": 0.12}
}
```

(The contour thins far less than the drawing shrinks: relative to the figure the line doubles from 1:50 to 1:200, which is the bolder small-scale manga look.)
The screentone (`dotMm` 0.22, `spacingMm` 0.3) is in paper millimetres and stays: that is why tone planes have a minimum paper width above.

## Tools (manga, this ticket)

- `T2/🧰️manga/author.py <category>/<slug> …`: serialiser for any asset. Reads the hand-typed sheet `T2/🧰️manga/<slug>.py` (`NOTES`, `DECISIONS[scale]`,
  `VOLUME_DECISIONS[scale]`, `draw(a, scale)`, `model(m, scale)`; helpers `P G S R L E K KL mx my text` as in `T1/🧰️manga-author.py`, solids as in
  `T1/🧰️manga-volumes-author.py`) and writes only the scales the sheet lists in `SCALES`, keeping every other scale of the file untouched.
  It only changes frames (view metres → bone-local) and rounds; every number is typed by hand in the sheet.
- `T2/🧰️manga/check.ts`, `T2/🧰️manga/look.sh`: validation and preview wrappers (see the header of each file).

## Lessons from chunk 00-approval (binding refinements)

- **White needs room.** A white (or toned) member narrower than three body pens on paper (about 55 mm in life at 1:100, 90 mm at 1:200, 180 mm at 1:500) closes up under its contour: draw it as a **solid black stroke at true width** (chair tubes at 1:100, cat legs at 1:200, the lamp mast at 1:500). A depth cue that was 50 % tone at 1:50 (far legs) becomes spot black at 1:100.
- **Tone needs room.** The dots are 0.3 mm apart: a tone plane narrower than 0.7 mm on paper shows no dots. Then it is black (shadow) or white (light), never a thin tone sliver.
- **Stroke widths are paper widths**: a tapered stroke peaks at 0.15 mm or more on paper (15 / 30 / 75 mm in life), which is what the table rows mean.
- **Glints only on blacks wider than 0.5 mm on paper** (car glass yes; the eye of a figure at 1:100 no).
- **Counts are a guide.** Assets that were already minimal at 1:50 (under 20 shapes) may keep up to 75 %; articulated assets keep one shape and one solid per bone the realistic scale draws, the reduction applies to their details.
- **Smooth vertices (`G`, "s") next to a far neighbour overshoot** (the tangent is a sixth of the chord between its neighbours): make corners sharp or add a point; look at the envelope number after every build.
- **1:500 in 3D**: the ink hull is 125 mm thick in life, so proud shadow plates are pointless on bodies under 1 m; let the hull be the shadow and keep only local blacks (hair, glass, tyres, trunk) and whole black bands (car base).
- **Cones**: a spike is `cap(base, tip, r, 0)`; its round base adds `r` above the base point, so keep `r` under the distance from the base to the envelope edge.
- **A scale the realistic asset does not draw is not authored** (`author.py` skips it): no 2D and no 3D there.
- **Regions** (`region=` an asset region id) fuse adjacent shapes of one coat or garment into one silhouette; use them for trunk, limbs and cloth so the bone seams do not print.
- The registry now carries pens for 100, 200 and 500; `look.ts` only falls back to the proposal above when a scale is missing.
