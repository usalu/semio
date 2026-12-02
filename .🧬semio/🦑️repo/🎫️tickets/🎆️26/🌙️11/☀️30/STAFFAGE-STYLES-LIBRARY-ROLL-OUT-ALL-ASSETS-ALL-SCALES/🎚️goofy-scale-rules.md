# 🎚️ Goofy Scale Rules

How a goofy rendition is generalised from 1:50 to 1:100, 1:200 and 1:500. Written by `goofy-a` (chunk `00-approval`) from the six approved
renditions and the realistic generalisation of the same assets. Binding for every goofy worker; the approved six at all four scales are the
worked examples (`S/🗂️catalog/<cat>/<slug>/🎭️styles/goofy/🔣️.json`, scripts `T2/🧰️goofy/<slug>.py`, library `T2/🧰️goofy/board.py`).

## The one idea

**The smaller the figure, the stronger the caricature.** Realistic generalisation removes what is below the printable feature. Goofy does the
same, but what stays is *swollen* instead of thinned: a goofy figure at 1:500 is a handful of fat coloured balls on ink hoses with a big top,
never a thin precise silhouette. The palette, the roundness, the big top and the ink hoses survive every scale; faces and fingers do not.

## Contour and what survives it

The contour is one round brush line at every scale (`paint.outline.factor` 2.5 on one pen for all roles). Pens needed in the registry
(added by the coordinator, together with `look.outline.scales` for the 3D hull):

| Scale | Pen (all roles) | Contour on paper | Contour `c` in metres | A figure is **small** when its largest extent is below | `penMm` of every shape of a small figure | Small contour on paper | Small contour `c` in metres |
|---|---|---|---|---|---|---|---|
| 1:50 | 0.2 | 0.5 mm | 0.025 m | 0.8 m (16 mm on paper) | 0.12 | 0.3 mm | 0.015 m |
| 1:100 | 0.16 | 0.4 mm | 0.04 m | 1.0 m (10 mm) | 0.08 | 0.2 mm | 0.02 m |
| 1:200 | 0.12 | 0.3 mm | 0.06 m | 1.2 m (6 mm) | 0.06 | 0.15 mm | 0.03 m |
| 1:500 | 0.08 | 0.2 mm | 0.10 m | 2.5 m (5 mm) | 0.04 | 0.1 mm | 0.05 m |

"Largest extent" is the larger of height and length of the realistic elevation box. A small figure states `penMm` on every 2D shape
(`Figure(slug, scale, pen=…)` of `board.py`); 0.1 mm is the thinnest contour the default print profile prints, so 0.04 is the floor. Examples:
the cat is small at every scale, the café chair from 1:100 on, a person only at 1:500, car, tree and lamp never. Tried and rejected: the chair at
1:500 with the full 0.2 mm contour is a black smudge with two red pixels.

Thresholds follow from the contour `c` of the figure at that scale (small or not):

- A **coloured blob** (anything not ink) must be at least **2 c** in its smaller dimension, or its colour drowns in its own contour.
- An **ink mark** (eye, smile, nut, knot hole, pupil) must be at least **1 c** across.
- A part below its threshold is, in this order: (1) **swollen** up to the threshold when it carries the identity of the figure and the swelling is
  at most a factor of 2 (pompom, nose, apples, headlights, bulb, ears, paws, gloves); (2) **merged** into its neighbour of the same swatch
  (fingers into the mitten, cuff into the mitten, hubcap nuts into the hubcap, lumps into the lobe); (3) **dropped** (buttons, smile, handles, knot holes).
- **Ink hoses never disappear**: hose and contour are the same ink, so a limb reads as one line. They get fatter instead: radius × 1.0 at 1:100,
  × 1.2 at 1:200, × 1.5 at 1:500 (of the 1:50 radius). One capsule per limb bone at every scale, so every pose still bends at every joint.
- `validRange` is the realistic asset's range of the same scale (75–150, 150–350, 350–1000). Where the realistic asset draws nothing at a scale
  (2D `unavailable`, e.g. domestic-cat 1:500) the goofy rendition draws nothing either (`representations` has no such key) but still models the body
  (`volumes[k]`, the engine allows exactly this case): `Figure.write` of `board.py` does it when no view is painted.

## What each scale is

| | 1:50 "the character" | 1:100 "the toy" | 1:200 "the pictogram" | 1:500 "the confetti" |
|---|---|---|---|---|
| 2D shapes per view | approved count | about 60–75 % | about 40–60 % | about 25–50 %, at least 2 swatches visible; never fewer than one shape per bone that moves on its own |
| 3D solids | approved count | about 60–75 % | about 40–60 % | about 25–50 %; never fewer than one solid per bone that moves on its own |
| Outlines | hand-placed spline blobs, lofts | spline blobs with fewer points (6–9), ellipses, capsules | ellipses and capsules; spline blobs (5–7 points) only for the one or two main masses | ellipses and capsules; a spline blob only for a mass that stands flat on the ground (foot, stump) or the one main body |
| 3D bodies | stacks of 8–13 round sections, ellipsoids, capsules, turned bodies | stacks of 6–8 sections | stacks of 5 sections or ellipsoids | ellipsoids, capsules, one turned body where the form is turned |
| Face | eyes, nose, smile (or grin) | eyes and nose, smile only if ≥ 0.05 m thick (else dropped) | nose and eye dots swollen to the ink mark | nose ball only (it still says where the figure looks); a car keeps its two headlight eyes without pupils |
| Hands, paws, feet | glove = cuff, palm, thumb, three fingers; shoe outline | mitten = palm blob and thumb; shoe blob | one ball per hand, one blob per shoe/paw | one ball per hand and per shoe, swollen to 2 c |
| Repeated small fruit, nuts, buttons | all | about two thirds, same positions | about one third, swollen | 3–6 swollen dots, enough to say "apple tree", never zero if they are the identity |
| Glazing | every bubble | every bubble | one bubble per side | one bubble band |
| Moving lids, wheels (own bones) | kept | kept | kept | kept as one blob per bone that is visible when it moves (lid), wheels always |

Rules that hold at **every** scale:

1. Same proportion rule as 1:50: the big top keeps its 1:50 size (person head one third, tree all crown, lamp bell, cat head). The envelope
   tolerance (0.25) is measured against the realistic body *of the same scale*, per view and per axis, so re-measure at every scale.
2. Same palette and the same swatch on the same part at every scale (a jumper that is sky at 1:50 is sky at 1:500). Never introduce a part at a
   coarse scale that the 1:50 does not have.
3. No corner anywhere, no box, no extrude: ellipsoid, capsule, revolve, loft with round sections only (super-ellipse exponent ≤ 3).
4. One figure: at each scale the 3D side/front/top silhouette equals the 2D elevation/front/plan of that scale (≤ 5 %). The simplest way and the
   one used for the approved six: from 1:200 on, every part is designed once as an ellipsoid/capsule in space and its three projections are the
   2D shapes (the same literal numbers typed by hand in both), so 2D and 3D agree exactly.
5. Every shape and solid stays on the bone it had at 1:50 (merged parts go to the bone of the larger partner). One pose and one clip are checked per asset and scale.
6. Ground contacts touch y = 0 at every scale (shoes, paws, tyres, feet of furniture, trunk foot): swelling a foot moves its centre up, not its sole down.
7. Paint order is authored far to near per view (`z`), as at 1:50; every mark is a filled blob, never a stroke.
8. Decisions `{en,de}` at every scale state: essence (one sentence of what the figure is at that size), proportions (what was swollen and by how much),
   simplified (what merged), omitted (what was dropped).

## Lessons of the approved six (do it this way)

- **Type a part once in space.** `orb` (ball), `pill` (hose between two points), `slab` (tipped ball), `limb` (hose along its bone), `rope` (bent hose),
  `pad` (cushion along its bone) and `skin` (stack of sections, with skin weights) of `board.py` write the solid and its 2D shapes from the same
  literal numbers. The lofts (`limb`, `rope`, `pad`, `skin`) are ONE shape for the three views, so they stay right in every pose: use them for
  everything that swings on its own bone (lids, hands, paws, tails, a body blended over a spine). A flat ellipse on a swinging bone is right at rest only
  (the car hatch at 1:50 shows open in the elevation alone; from 1:100 on it is a `pad` and opens in the three views).
- **A shell on a ball** (cap on a head, roof on a bubble): the solid is a ball that swells out of the other; in 2D either a crescent outline by hand
  (1:100, 1:200) or, at 1:500, a lens that sits on top and is painted after the ball.
- **Things on the far side that stick out of the outline** (apples on a crown) are painted *before* the masses of that view, so the 2D outline is the
  outline of the body; the ones on the near side are painted after them.
- **Every bone that moves on its own keeps its own shape and solid**, however small the scale: the cat keeps 16 hoses at every scale, the car its two
  lids and four wheels. The counts of the table bend to this; the generalisation is then in the outlines (sections, points), not in the number of parts.
- **Swelling pushes a part into the ground** in poses that lay it down (the cat's tail and hocks when it sits: 11 mm at 1:50, 12 to 19 mm at the coarser
  scales). Standing contacts are exact (|y| < 1 mm) because feet, paws and tyres are raised by what they were swollen.
- **Tessellation is coarser at coarser scales** (chord 0.04 mm of paper): a turned tyre can float or sink by 2 to 3 mm at 1:100. Use ellipsoids for tyres
  from 1:200 on and shift the axis of a turned one until `look.ts` prints `ground … 0.0000`.
- **Envelope margins of people are thin** (head and nose take 17 to 20 % of the depth at rest and up to 22 % in `pointing`): never swell the nose or
  the back of the head beyond the 1:50 extent, swell them sideways and downwards instead; check `pointing`-like poses and one clip instant per scale.
- **A body-only scale** (the asset draws nothing there): paint no view, `write(None, body_decisions)`; `look.ts` then shows the body in three
  orthographic views because nothing can be depicted at that scale.

## Per kind

| Kind | 1:100 | 1:200 | 1:500 |
|---|---|---|---|
| People | head, cap/hair blob, eyes, nose, fat smile; pear jumper and shorts as blobs; hoses; mittens with thumb; shoe blobs; no buttons, cuffs, fingers | head, cap, swollen nose and eye dots; jumper and shorts as ellipses; hoses × 1.2; ball hands; ellipse shoes; pompom swollen | head and cap, nose ball; jumper ball, shorts ball; hoses × 1.5; ball hands and ball shoes of at least 2 c (0.1 m with the small pen) |
| Animals | bean, ball head, ears, eyes, nose, one hose per leg bone, paws, tail knob | bean as ellipsoid, ball head, swollen ears, nose, hoses, paws; no eyes if below the ink mark | bean, head, ears as one bump each, hoses, paws as balls (only if the realistic scale exists) |
| Vegetation | all lobes, half the lumps, two thirds of the fruit, trunk with knot hole | main lobes only (5–7), no lumps, one third of the fruit swollen × 1.3, trunk without knot | 3–4 lobes, 4–6 fruit swollen × 2, trunk as one turned stump |
| Furniture | all parts, tufts/buttons dropped below the mark size | legs, seat, back as capsules and ellipsoids; stretchers dropped | seat blob, back blob, legs as four fat capsules |
| Vehicles | body, dome, all bubbles, eyes with pupils, grin, bumpers, tyres, hubcaps without nuts; no handles; mirrors kept | body, dome, one bubble per side and windscreen, eyes with pupils, bumpers, tyres with hubcaps, lids | body, dome, one glazing band, two headlight eyes, tyres as ink doughnuts with a hub dot, lids as pads |
| Objects | all parts | collars/beads merged into the pole | foot, pole, bend, top and its glowing ball swollen |

## 3D look

The registry `look.outline.widthMm` (0.5) is the paper width at 1:50; the hull follows the pen of the scale (0.4 / 0.3 / 0.2 mm) once the
registry carries per-scale pens. Unlit flat colour at every scale.

## Tools

All in `T2/🧰️goofy/`, usage in the docstring of each file; run the TypeScript ones as `repo capacity run --memory=1500 --cpu=1 -- <bun> <file> …`.

| File | What |
|---|---|
| `board.py` | `Figure(slug, scale, pen=None)`: drawing board and modelling bench. Literal numbers in rest-pose metres (ahead, up, left) are carried into the frame of their bone; `paint(view, ids…)` states the paint order far to near; `write(decisions, body_decisions)` writes that one scale and leaves every other scale of the file byte for byte as it is. Fetches the frames on demand. |
| `frames.ts` | rest frame of every bone, poses, clips, materials and the realistic 2D and 3D boxes per scale of any assets → `T2/🗑️generated/goofy/frames/<slug>.json` |
| `look.ts` | per scale: `validateRendition`, counts, lowest point, 3D envelope (pose and rest), 2D envelope and 3D-on-2D silhouette per view; one PNG with the real depiction of the three views, the silhouettes, the styled axonometric from four cameras and the views at twice paper size. `--pose`, `--clip … --t …`, `--check true` (no picture) |
| `schema.ts` | ajv against `S/🧬️schema/🎭️style/🔣️.json` |
| `<slug>.py` | the six worked examples: `street-lamp`, `cafe-chair`, `city-car`, `apple-tree`, `domestic-cat`, `standing-adult` (one function per scale: `toy`, `pictogram`, `confetti`) |
