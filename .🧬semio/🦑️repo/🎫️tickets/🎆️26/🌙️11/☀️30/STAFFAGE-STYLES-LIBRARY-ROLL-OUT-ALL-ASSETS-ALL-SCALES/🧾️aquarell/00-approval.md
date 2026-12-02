# 🧾️ Aquarell `00-approval`: the six approved assets at 1:100, 1:200 and 1:500

Worker `aquarell-a`. S = `🎓️teaching/🏛️architecture/🧍️staffage`. Files: `S/🗂️catalog/<category>/<slug>/🎭️styles/aquarell/🔣️.json`, each gained
`representations` and `volumes` for `100`, `200` and `500`; `50` is byte for byte what it was (checked against `HEAD`: equal for all six).
Also written: `🎚️aquarell-scale-rules.md` (the per-scale rule of the style) and the tools of the aquarell hand in `🧰️aquarell/`.

## How it was made

One sheet per asset (`🧰️aquarell/<slug>.py`), one function per scale, every point, section and solid placed by hand as literal numbers. The board
(`🧰️aquarell/board.py`) only lays the spline through the placed points, carries elevation strokes into their bone frame, rounds soft bodies and
writes the two keys of the scale. Nothing is converted from the realistic geometry, from another style or from another scale; figure and cat use
the same hand-placed sections for the 2D soft body and the 3D solid.

## Per asset

Shapes are non-ground + ground per view (elevation / front / plan). Envelope 2D = largest edge deviation of a view against the realistic drawing of
the same scale; envelope 3D = largest axis deviation at rest; silhouette = largest edge deviation of the 3D silhouette against the aquarell 2D of
the same scale. Tolerance of the style 8 %.

| Asset | Scale | 2D shapes | Solids | Env. 2D | Env. 3D | Silh. | What it is |
|---|---|---|---|---|---|---|---|
| standing-adult | 100 | 27+1 / 28+1 / 19+1 | 27 | 3.1 % | 2.7 % | 0.0 % | a soft body per limb segment with three sections, ochre spindle on the hoodie, ultramarine spindles on thighs and shanks, hood, face of two dots and a nose, 2 to 3 pencil strokes |
| | 200 | 18+1 / 18+1 / 17+1 | 19 | 3.2 % | 2.7 % | 0.0 % | head with neck, hoodie, two strokes per arm with a skin dot, two per leg, one spindle on torso and near thigh, no face |
| | 500 | 12+1 / 12+1 / 11+1 | 13 | 4.9 % | 2.1 % | 0.0 % | head dot with sepia touch, hoodie wash over the seat, one stroke per leg with shoe touch, two per arm, one ultramarine drop |
| apple-tree | 100 | 38+1 / 34+1 / 29+1 | 36 | 1.6 % | 1.4 % | 0.9 % | seven clouds with larger scallops, 13 marks in three steps, six apples, trunk, leader, four limbs, root flare with cool glaze |
| | 200 | 17+1 / 15+1 / 13+1 | 17 | 1.0 % | 1.3 % | 0.6 % | four clouds (west, east, core, top), two deep touches, one cool, one sun, four apples, trunk with flare and shade, leader, two limbs |
| | 500 | 6+1 / 6+1 / 5+1 | 7 | 1.3 % | 1.3 % | 1.1 % | one scalloped crown wash, one deep drop, three apples, trunk stroke |
| domestic-cat | 100 | 42+2 / 40+2 / 40+2 | 39 | 1.0 % | 1.0 % | 0.4 % | an outline-free ochre body per bone, far legs warm sienna, belly shade, two stripes, tail ring, paper bib and muzzle, eye dot, 3 to 4 pencil strokes |
| | 200 | 27+2 / 25+1 / 26+1 | 25 | 1.2 % | 2.0 % | 1.2 % | three trunk bodies, head, ears, five tail strokes, ten leg strokes, belly shade, one stripe, paper bib, 1 to 2 pencil strokes |
| | 500 | none (3D only) | 12 | n/a | within tolerance | n/a | trunk with belly drop, neck, head, two ears, two tail strokes, one stroke per leg |
| cafe-chair | 100 | 7 / 10 / 8+1 | 16 | 0.8 % | 0.8 % | 1.2 % | tubes as 30 mm ultramarine brush lines, sienna boards with one second wash and one cool touch, stretcher as pencil |
| | 200 | 6 / 8 / 3+1 | 11 | 2.7 % | 1.0 % | 1.2 % | six 50 mm tube strokes, seat and apron one warm band, backrest, rail, one sienna touch per view |
| | 500 | 2 / 3 / 3+1 | 6 | 2.4 % | 0.9 % | 1.5 % | the frame as one ultramarine silhouette wash, a sienna touch for the back, seat with one drop in plan |
| city-car | 100 | 21+1 / 15+1 / 14+1 | 32 | 1.4 % | 0.7 % | 0.8 % | pale loaf, full alizarin below the belt, cool sill glaze, windows reserved with one pale and one deep reflection, tyre rings with paper hubs, three pencil lines, lights, mirrors |
| | 200 | 13+1 / 11+1 / 9+1 | 22 | 1.4 % | 0.5 % | 3.7 % | loaf with one alizarin band, one reserved glass band with one reflection, tyres with paper dot, one door line, light and mirror touches |
| | 500 | 7+1 / 6+1 / 5+1 | 10 | 5.0 % | 4.0 % | 2.9 % | body wash, glass touch, two tyre touches, one alizarin drop, bonnet and tailgate as contours on their hinges |
| street-lamp | 100 | 12+1 / 10+1 / 8+2 | 11 | 2.1 % | 0.9 % | 0.9 % | column stroke with neutral-tint shade and sepia core, granulating plinth with shade, bracket, strut, lantern pebble with shade, ochre lens and halo |
| | 200 | 7+1 / 5+1 / 5+2 | 7 | 0.1 % | 0.6 % | 0.6 % | column with one shade running up from the plinth, bracket, strut as pencil, lantern, one ochre touch |
| | 500 | 6+1 / 5+1 / 5+1 | 6 | 0.5 % | 0.1 % | 0.2 % | plinth dab, column brush line, arm stroke, lantern pebble, ochre dot, one drop at the foot |

The chair keeps its 1:50 decision: no ground stroke in the elevations (every chair bone tips with the root), a puddle in plan.

## Validation

- `🧰️check-styles-all.ts --style aquarell --asset <the six>`: 6 renditions, 23 scales, 0 rendition problems (the one problem printed is
  `manifest-styles-mismatch` of `leaning-person`, another style's file in progress).
- `🧰️check-volumes.ts`: all valid. `🧰️aquarell/schema.ts` (ajv against `S/🧬️schema/🎭️style/🔣️.json`): six files valid.
- Rig, looked at or measured with `🧰️aquarell/look.ts` and `look3d.ts` at every scale: standing-adult pose `pointing` (2D and 3D) and clip `fanning`
  0.5 s; domestic-cat pose `sitting-tail-wrapped` (2D and 3D) and clip `walk-cycle` 0.3 s; city-car `hatch-open`; apple-tree clip `gust` 0.6 s;
  street-lamp clip `pole-sway-in-gust` 0.5 s; cafe-chair `tilted-on-two-legs`. Kernel volume validators ok in every one, nothing detaches.
- Seen as pictures (real depiction pipeline, light-solid, the three views, every scale side by side): all six in their default pose, adult
  `pointing`, cat `sitting-tail-wrapped`; 3D contact sheets of lamp 1:200, chair 1:100 and car 1:200 `hatch-open`. Not looked at as pictures:
  the other 3D contact sheets (numbers only), the line and dark views of the new scales, and the 3D body of the cat at 1:500 (validators only: there
  is no drawing to lay it over).

## Open issues

- **Cat at 1:500 has no drawing** (the realistic one is `unavailable`); its rendition has the 3D body only, as `🧾️tools-ready.md` allows.
- **Car `hatch-open`, front view**: the flat front shape of the tailgate does not rise with the hinge (3D against 2D 14 to 17 % in that pose, the
  same as the approved 1:50 with 11.7 %). A `solid` placement on the hatch bone would fix it at every scale including 1:50.
- **Adult at 1:500 in `fanning`**: the forearm stroke takes the hand in, so the reach of the fanning hand is 13 % short of the realistic one in
  that pose (rest and default pose are inside the tolerance; 1:100 and 1:200 keep the hand and are within 6 %).
- **Car at 1:500** has no mirrors (0.2 mm on paper), so its width is 4 to 5 % under the realistic one, inside the tolerance.
- **Lower legs of the cat** and the 1:500 limbs do not fold at every joint (see `simplified` of each scale).
- **Line views** of the cat stay sparse (2 to 4 graphite strokes), as at 1:50.
- **Ground washes are 2D only** (already on the fix list).
- The pencil of 1:500 (0.13 mm × 0.8) is heavy against a 3 mm figure when magnified; at true size it reads as a contour. No registry change asked.

## Registry

No change needed: the pens proposed in `🎚️aquarell-scale-rules.md` are in the registry.
