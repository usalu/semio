# 🧾️ Manga · chunk `01-humans` (worker `manga-b`)

`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T2` = this ticket. Scales 1:50, 1:100, 1:200, 1:500 for
`👤️humans/barista`, `basketball-player`, `child-on-kick-scooter`, `construction-worker-with-shovel`, `courier-with-hand-truck`.
Files written: `S/🗂️catalog/👤️humans/<slug>/🎭️styles/manga/🔣️.json` (new, five files). Nothing else in the catalog was touched.

## How it was made

- One hand-typed sheet per asset, `T2/🧰️manga/<slug>.py`, in the format of `T2/🧰️manga/author.py` (manga-a): every vertex and section is a literal number in
  rest-pose metres or in the frame of its bone. Rebuild: `python3 T2/🧰️manga/author.py 👤️humans/<slug>`.
- `T2/🧰️manga/b-kit.py` (mine): frame helpers only. A part typed once stands in the drawing as a `loft` shape (the projection of the part in all three
  views, README "Loft shapes") and in the body as the same loft solid, so 2D and 3D are one figure by construction and stay one in every pose.
  Faces, hair, strokes, glints and shadow planes that only one view shows are drawn per view (`P`, `G`, `K`, `E` of the T1 author tool).
- Checks: `T2/🧰️manga/look.ts` (schema with ajv, `validateRendition` with the proposed pens, envelopes), `b-box.ts` (2D box edge by edge, every pose
  and one instant of every clip), `b-sil.ts` (rest silhouette 3D vs 2D in rig coordinates), `b-look.sh` (draft, check, magnified tiles),
  `b-eval.ts`, `b-study.py`, `b-real.ts` (study of the realistic asset: frames, extremes, what each scale keeps).
- Looked at every scale of every asset as PNG (elevation, front, plan, two axonometric views of the styled body) and iterated; one further pose per asset.

## The hand (as the approved adult, extended where these assets needed it)

- Four inks only. White cloth and skin get a 20 % plane on the side away from the light, 50 % cloth a spot-black plane, **spot-black cloth gets a thin
  white rim band on the corner towards the light** (barista jersey, leggings, shirts, trousers): the same rule mirrored, so black limbs separate from black torsos.
- Shadow and rim planes are corner bands (a small boxy loft pushed to the +x/+z or -x/-z corner): a band in elevation and front, a proud corner in 3D.
- Folds, seams, finger lines and glints are cones (a tapered stroke in every view and a spike in 3D).
- Small white parts (face, hands, shoes, vessels, helmets) take the `detail` pen at 1:200 and 1:500 so the contour does not close them.

## Per asset

Shapes = elevation / front / plan. Envelope 2D = worst edge per view in the default pose; 3D = worst axis at rest (tolerance 5 %). Silhouette = 3D body against the 2D drawing at rest.

### barista

Hair pulled into a spiky bun (cones on `hair-bun`), black jersey with white rims, white apron (bib on `torso`, two skirt halves on the thighs) with a 20 %
plane, 50 % jeans, white sneakers on black soles, every finger two square lofts on its own bones at 1:50 (one at 1:100) so the hands close around the
white cup and the steel jug (round lofts on `cup` and `milk-jug`, black shadow planes, coffee and latte art in plan).

| Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette |
|---|---|---|---|---|---|
| 1:50 | 82 / 93 / 56 | 124 | 1.5 / 3.2 / 1.0 % | 2.3 % | 0.6 % |
| 1:100 | 54 / 60 / 42 | 78 | 1.5 / 3.2 / 2.2 % | 3.2 % | 1.0 % |
| 1:200 | 28 / 27 / 23 | 36 | 1.3 / 2.9 / 2.6 % | 3.7 % | 0.6 % |
| 1:500 | 12 / 14 / 14 | 19 | 3.2 / 3.3 / 3.5 % | 3.3 % | 1.2 % |

Poses `steaming-milk`, `serving-cup`, clips `latte-art-pour`, `idle-breathing`, `serve-to-guest` @0.4 s: 2D box within 3.9 % at every scale.

### basketball-player

Short spikes over a white headband loft, 50 % jersey with black planes and a white 7 (extruded plate in 3D), black shorts with white stripe, bare white
limbs with 20 % planes, black high-tops on white soles, finger wedge on `fingers` cut by three black sheets, ball as a sphere (faceted loft in 2D) with
three black seam discs. The rig rests with its root at the origin, so the sheet types heights above the soles (`grounded(…, 1.04657)` of the kit).

| Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette |
|---|---|---|---|---|---|
| 1:50 | 77 / 81 / 44 | 98 | 0.9 / 0.8 / 1.6 % | 0.8 % | 0.3 % |
| 1:100 | 51 / 54 / 37 | 64 | 1.5 / 0.7 / 1.5 % | 1.2 % | 0.3 % |
| 1:200 | 26 / 27 / 24 | 32 | 1.1 / 0.9 / 1.9 % | 1.2 % | 0.3 % |
| 1:500 | 19 / 19 / 15 | 22 | 2.9 / 2.3 / 2.3 % | 3.2 % | 3.1 % |

Poses and clips: within 4.2 % except `standing-with-ball` and `idle-breathing` at 1:200 (5.7 %, not the validated default pose).
`look.ts` prints 52 % for the rest silhouette of this asset because it grounds the body but not the drawing; `b-sil.ts` gives the numbers above.

### child-on-kick-scooter

White helmet loft with black plane and vents, pale fringe and spiky ponytail drawn white (blond), very large eyes, white jacket with 20 % plane and black
zip, black backpack, black leggings with white rims, white sneakers; scooter of black tubes on `frame` (deck, neck arm, head tube, stem, fork, fender,
struts), white handlebar with black grips, wheels of tyre, white rim and a five-blade star on the wheel bones.

| Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette |
|---|---|---|---|---|---|
| 1:50 | 78 / 73 / 46 | 101 | 0.3 / 0.2 / 0.3 % | 0.3 % | 0.3 % |
| 1:100 | 57 / 56 / 37 | 67 | 0.3 / 0.1 / 0.3 % | 0.7 % | 0.6 % |
| 1:200 | 30 / 27 / 25 | 31 | 0.3 / 1.1 / 1.1 % | 1.1 % | 0.0 % |
| 1:500 | 20 / 20 / 19 | 20 | 0.3 / 0.3 / 0.5 % | 0.8 % | 0.0 % |

Poses `pushing-off`, `braking`, `kick-00…02`, clips `kick-and-glide`, `glide-and-brake` @0.4 s: within 3.6 %.

### construction-worker-with-shovel

White hard hat (dome, rim, peak, ridge, black plane), heavy brows, 20 % stubble, black shirt with white rims, 20 % vest with white band rings and brace
slabs and a 50 % plane, 50 % trousers with black planes, black knee pads, pocket plates, black boots on white soles, white glove fists; shovel on its own
bone: white shaft, black D-grip and socket, white blade with one black plane (shaft spot black from 1:200 down, never thickened).

| Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette |
|---|---|---|---|---|---|
| 1:50 | 70 / 80 / 40 | 92 | 0.4 / 2.0 / 2.3 % | 0.8 % | 0.7 % |
| 1:100 | 51 / 55 / 33 | 58 | 0.4 / 2.5 / 2.5 % | 1.3 % | 0.8 % |
| 1:200 | 27 / 27 / 23 | 27 | 0.8 / 1.8 / 2.6 % | 1.3 % | 0.0 % |
| 1:500 | 19 / 19 / 18 | 19 | 0.6 / 2.6 / 2.6 % | 1.1 % | 0.0 % |

Poses `prying-soil`, `lifting-soil`, `resting-on-shovel`, clips `dig-cycle`, `idle-breathing` @0.4 s: within 4.6 %.

### courier-with-hand-truck

Black peaked cap with white cuff, 20 % jacket with white band rings and a 50 % plane, black trousers with white rims, black boots on white soles, white
glove fists; hand truck on `hand-truck` / `truck-lift`: black rails, bows, handle, braces, struts, toe plate, tyres with white rims and hubs; three
stepped 20 % parcels on `parcels` with 50 % slabs, black tape and a white label. At 1:200 the jacket turns white so the parcels carry the one screentone.

| Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette |
|---|---|---|---|---|---|
| 1:50 | 74 / 81 / 50 | 116 | 0.4 / 0.7 / 0.7 % | 0.1 % | 0.7 % |
| 1:100 | 52 / 62 / 42 | 66 | 0.4 / 0.7 / 0.7 % | 0.3 % | 0.4 % |
| 1:200 | 30 / 32 / 28 | 34 | 0.1 / 0.7 / 0.7 % | 0.3 % | 1.1 % |
| 1:500 | 22 / 22 / 21 | 22 | 0.1 / 0.1 / 0.1 % | 0.7 % | 0.0 % |

Poses `tilted-back`, `parked-upright`, `walking-contact`, clips `push-walk`, `tilt-and-settle` @0.4 s: within 1.7 %.

## Validation

- All five files: style schema (ajv) ok, `validateRendition` 0 issues at all four scales (bones, swatches, materials, kernel volume validators, 2D and 3D
  envelope), with the pens of `T2/🎚️manga-scale-rules.md` taken in memory.
- `validRange` of every scale is the asset's (the scooter child's 1:200 and 1:500 ranges are 150–330 and 330–1000).

## Open issues

1. **Registry (coordinator):** `S/🗂️catalog/🎭️styles/manga/🔣️.json` still has pens for `"50"` only. Until the pens for 100, 200 and 500 proposed in
   `T2/🎚️manga-scale-rules.md` are added, `validateRendition` reports `style-range-invalid` for those scales of every manga rendition.
2. **Counts above the scale rules.** 1:500 draws 12–22 shapes per view and 19–22 solids where the rules ask for 3–12 and 4–20: these figures carry a
   second object (vessels, ball, scooter, shovel, hand truck with three parcels) on bones of its own, and every limb segment needs its own loft to follow
   the poses. 1:50 solid counts (92–124) are above the typical 20–60, as the approved adult (95) is.
3. **1:500 in 3D.** With the 0.25 mm ink hull (125 mm in life) the white parts of the 1:500 bodies nearly close (apron, faces, shoes, parcels are still white,
   limbs read black). That is the registry `look`, the same for every manga asset.
4. **Static paint order.** `z` is typed for the default pose and the rest pose; in poses where an arm crosses to the other side of the trunk the order
   cannot follow (as in the approved renditions).
5. **Hands.** The courier's and the worker's gloves are closed fists on `hand` (their finger bones rest in a grip); only the barista has fingers on finger
   bones. The basketball player's finger wedge stays straight where the realistic fingers curl around the ball.
6. `look.ts` (manga-a) compares the rest silhouette wrongly for a rig that rests with its root at the origin (basketball-player); use `b-sil.ts` there.
