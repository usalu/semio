# 🧾️ Goofy · Chunk 00-approval · 1:100, 1:200, 1:500 of the six approved assets

Worker `goofy-a`. Scales 100, 200 and 500 added to the six approved goofy renditions; their 1:50 (2D, 3D, provenance) is unchanged, checked
against `HEAD` after the last write (equal JSON for `representations["50"]`, `volumes["50"]` and `provenance` of all six files).

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T2` = this ticket.

| What | Where |
|---|---|
| Renditions | `S/🗂️catalog/{👤️humans/standing-adult, 🌳️vegetation/apple-tree, 🐕️animals/domestic-cat, 🛋️furniture/cafe-chair, 🚜️vehicles/city-car, 🪑️objects/street-lamp}/🎭️styles/goofy/🔣️.json` |
| Scale rules (binding for goofy) | `T2/🎚️goofy-scale-rules.md` |
| Per-asset scripts (every number typed by hand, one function per scale) | `T2/🧰️goofy/{standing-adult, apple-tree, domestic-cat, cafe-chair, city-car, street-lamp}.py` |
| Board, frames, look, schema | `T2/🧰️goofy/{board.py, frames.ts, look.ts, schema.ts}` |

Regenerate one asset: `python3 T2/🧰️goofy/<slug>.py [100 200 500]`, then
`repo capacity run --memory=1500 --cpu=1 -- <bun> T2/🧰️goofy/look.ts --asset <category/slug> --scale 100,200,500 [--pose … | --clip … --t …]`.

## Result per asset and scale

Envelope 3D: styled body against the realistic body of the same scale at rest, per axis ahead / up / left (tolerance 25 %). Envelope 2D: per view
elevation / front / plan, default pose. Silhouette: 3D body projected against the 2D drawing of the same scale, elevation / front / plan (limit 5 %).
Ground: lowest point of the body in the default pose.

| Asset | Scale | Shapes e / f / p | Solids | Envelope 3D | Envelope 2D | Silhouette | Ground |
|---|---|---|---|---|---|---|---|
| standing-adult | 1:100 | 22 / 23 / 20 | 23 | 16.1 / 3.4 / 11.4 % | 20.2 / 17.0 / 20.0 % | 1.3 / 0.0 / 1.1 % | 0.000 m |
| | 1:200 | 19 / 20 / 18 | 20 | 13.0 / 4.6 / 12.8 % | 17.9 / 18.5 / 18.8 % | 0.9 / 0.0 / 1.5 % | 0.000 m |
| | 1:500 | 18 / 18 / 18 | 18 | 17.9 / 4.3 / 15.2 % | 18.3 / 17.5 / 20.3 % | 0.1 / 0.0 / 0.0 % | 0.000 m |
| apple-tree | 1:100 | 23 / 23 / 25 | 36 | 0.2 / 0.1 / 0.5 % | 0.1 / 0.8 / 0.7 % | 0.0 / 0.6 / 0.3 % | 0.000 m |
| | 1:200 | 13 / 15 / 16 | 17 | 0.2 / 0.4 / 5.4 % | 0.4 / 5.3 / 5.3 % | 0.0 / 0.1 / 0.1 % | 0.000 m |
| | 1:500 | 10 / 10 / 11 | 11 | 1.5 / 2.9 / 1.5 % | 2.9 / 2.9 / 1.8 % | 0.3 / 0.0 / 0.3 % | 0.000 m |
| domestic-cat | 1:100 | 28 / 29 / 27 | 29 | 8.0 / 13.2 / 17.7 % | 13.2 / 18.2 / 18.2 % | 0.0 / 0.0 / 0.0 % | 0.000 m |
| | 1:200 | 28 / 29 / 27 | 29 | 8.7 / 13.0 / 17.7 % | 13.1 / 19.9 / 19.9 % | 0.1 / 0.1 / 0.0 % | 0.000 m |
| | 1:500 | body only | 27 | 8.9 / 11.5 / 19.5 % | none (no drawing) | none | 0.001 m |
| cafe-chair | 1:100 | 6 / 11 / 11 | 12 | 3.9 / 0.1 / 0.2 % | 6.2 / 1.6 / 3.0 % | 2.1 / 0.2 / 0.8 % | 0.000 m |
| | 1:200 | 4 / 6 / 6 | 6 | 2.5 / 0.1 / 1.1 % | 5.1 / 1.7 / 5.2 % | 0.8 / 1.3 / 1.4 % | 0.000 m |
| | 1:500 | 4 / 6 / 6 | 6 | 2.5 / 0.1 / 0.3 % | 2.5 / 1.6 / 2.5 % | 0.0 / 0.1 / 0.0 % | 0.000 m |
| city-car | 1:100 | 14 / 16 / 13 | 29 | 0.4 / 0.1 / 2.9 % | 0.6 / 1.1 / 1.1 % | 0.5 / 1.8 / 1.8 % | 0.000 m |
| | 1:200 | 11 / 13 / 11 | 21 | 0.0 / 0.5 / 2.1 % | 0.8 / 1.6 / 1.6 % | 0.8 / 0.5 / 0.5 % | 0.000 m |
| | 1:500 | 10 / 11 / 11 | 15 | 0.1 / 0.3 / 2.1 % | 0.3 / 1.6 / 1.6 % | 0.3 / 0.5 / 0.5 % | 0.000 m |
| street-lamp | 1:100 | 6 / 6 / 4 | 6 | 2.7 / 0.1 / 6.8 % | 2.5 / 7.6 / 6.9 % | 0.5 / 0.7 / 0.1 % | 0.000 m |
| | 1:200 | 5 / 5 / 4 | 5 | 2.4 / 0.1 / 6.5 % | 2.4 / 8.0 / 7.9 % | 0.8 / 1.3 / 1.2 % | 0.000 m |
| | 1:500 | 5 / 5 / 4 | 5 | 3.8 / 0.1 / 3.7 % | 3.7 / 4.0 / 4.0 % | 0.3 / 0.2 / 0.3 % | 0.000 m |

For comparison, 1:50 (approved): adult 30 / 33 / 28 shapes and 38 solids, tree 23 / 23 / 24 and 50, cat 28 / 29 / 27 and 29, chair 6 / 9 / 3 and 12,
car 20 / 15 / 14 and 38, lamp 6 / 6 / 4 and 6.

## What was built

- **standing-adult.** 1:100 "the toy": head, jumper and shorts are one loft each (nine and seven sections, the same loft in the three views),
  mittens (palm with the fingers in it, thumb), one ellipsoid per shoe, eyes, swollen nose and pompom, a fat smile; buttons, cuffs, fingers and brim dropped.
  1:200 "the pictogram": head, jumper, shorts as ellipsoids, ball hands, hoses × 1.2, eye dots and nose swollen, cap as a crescent. 1:500 "the
  confetti": a small figure (pen 0.04, 0.1 mm contour), four stacked dots yellow / cream / blue / red on hoses × 1.5, ball hands, ellipse shoes, the
  nose as the last face mark, the cap a lens on the head.
- **apple-tree.** 1:100: nine lobes with shallow lumpy outlines, six lump balls, sixteen 0.42 m apples, stump of three turned pieces with knot holes.
  1:200: one ellipsoid per foliage bone (seven; the two extra side lobes merged into a wider core), eight apples of 0.54 m, stump of two pieces.
  1:500: four fat ellipsoids (west, east, middle, top), six apples of 0.8 m, one turned stump. Apples on the far side that stick out of the outline are
  painted behind the lobes, so the 2D outline is that of the body.
- **domestic-cat.** A small figure at every scale (pens 0.08 and 0.06). Bean as one loft blended over the spine bones (seven and five sections, the
  same loft in the three views), ball head, cone ears, one hose per leg and tail bone (16; each bone moves on its own), paw and tail-knob pads.
  1:200: hoses × 1.2, paws, nose and eye dots swollen. 1:500: body only, 27 solids (the cat draws nothing at 1:500; the engine allows a body without a
  drawing exactly there), hoses × 1.5, ball ears and paws, no eyes.
- **cafe-chair.** A small figure from 1:100 on (pens 0.08 / 0.06 / 0.04). 1:100: all twelve solids with calmer outlines, legs drawn in the plan too
  (the tilted pose is right in the plan now, 3.8 % instead of the 15.6 % of 1:50). 1:200 and 1:500: pillow and balloon as two ellipsoids on four
  capsules, posts merged into the balloon, stretchers and tufts dropped.
- **city-car.** 1:100: bean of nine and dome of six sections, the five glass bubbles and the hatch bubble, eyes with pupils, grin, bumpers, mirrors
  as ears on the shoulders, turned tyres with plain hubcaps; handles, nuts, stalks, hinge knob dropped. 1:200: one bubble per side, tyres as
  ellipsoids, no grin, mirrors or taillights. 1:500: a bean of five sections under one glass bubble with a red roof lens, two ball eyes, four ellipsoid
  tyres with hub dots. Bonnet and hatch are lens pads on their bones as ONE loft for the three views, so `hatch-open` and `bonnet-open` are right in
  elevation, front and plan (silhouette ≤ 1.8 %; at 1:50 the open hatch shows in the elevation only).
- **street-lamp.** 1:100: all six parts, the neck one bent hose shared by the three views. 1:200: collar merged into the pole. 1:500: foot, pole,
  bend, an acorn bell (tapered capsule) and the bulb swollen from 0.38 to 0.46 m.

## Checks

- `T2/🧰️goofy/schema.ts` (ajv): schema ok for the six files.
- `T2/🧰️check-styles-all.ts --style goofy --asset <the six>`: no problem in these renditions (the 7 problems it prints are
  `manifest-styles-mismatch` rows of other assets, the coordinator's manifest sync). `T2/🧰️check-volumes.ts`: "volumes: all valid (6 files)".
- Real depiction (`depict`, light-solid, the three views and the styled axonometric) accepted at every drawn scale; pictures looked at for every asset
  at 1:100, 1:200 and 1:500 (the cat's 1:500 body in the three orthographic views).
- Poses and clips, every scale, validators ok and inside the tolerance:

| Asset | States checked | Largest 2D envelope | Largest 3D envelope in the pose | Largest silhouette |
|---|---|---|---|---|
| standing-adult | `pointing`, `arms-crossed`, `hands-warming`, `fanning` 1.0 s, `idle-breathing` 1.25 s and 3.75 s, `shiver` 0.3 s | 22.4 % (`pointing`, plan, 1:100) | 20.9 % | 2.8 % |
| apple-tree | `gale-windfall`, `breeze-sway` 0.6 s | 5.3 % | 5.4 % | 0.6 % |
| domestic-cat | `sitting-tail-wrapped`, `stretch-deep`, `walk-cycle` 0.3 s | 19.9 % | 20.1 % | 0.1 % |
| cafe-chair | `tilted-on-two-legs`, `pull-out-and-sit` 0.5 s | 6.2 % | 3.9 % | 3.8 % |
| city-car | `hatch-open`, `bonnet-open`, `park-and-open-hatch` 8 s, `drive-by` 2.4 s | 2.9 % | 2.9 % | 1.8 % |
| street-lamp | `lit-in-wind`, `pole-sway-in-gust` 2 s | 8.0 % | 6.8 % | 1.3 % |

## Rules found on the way (all in `🎚️goofy-scale-rules.md`)

- Contour per scale 0.5 / 0.4 / 0.3 / 0.2 mm (pens 0.2 / 0.16 / 0.12 / 0.08, in the registry now) and a **small-figure pen** (0.12 / 0.08 / 0.06 /
  0.04) below 0.8 / 1.0 / 1.2 / 2.5 m: the chair at 1:500 with the full contour was a black smudge.
- Thresholds from the contour `c`: coloured blob ≥ 2 c, ink mark ≥ 1 c; swell (≤ 2 ×), merge, drop, in that order; ink hoses fatten × 1.0 / 1.2 / 1.5.
- One shape and one solid per bone that moves on its own, at every scale; lofts shared by the three views for everything that swings.

## Open issues

1. **3D hull of small figures.** `look.outline.scales` gives one hull width per scale (0.4 / 0.3 / 0.2 mm). For small figures (cat, chair from 1:100,
   people at 1:500) the 2D drawing uses the small pen, the styled axonometric still draws the full hull: the chair and the adult at 1:500 are almost
   all ink in the axonometric. Needed (registry and engine, not done here): a per-rendition or per-scale-and-size hull width, e.g. `penMm` of the
   rendition's shapes × `outline.factor` as the hull of that figure.
2. **Swollen parts in lying poses.** `sitting-tail-wrapped` puts the cat's tail and hocks 12 mm (1:100), 17 mm (1:200) and 19 mm (1:500) below the
   ground, because the pose is solved for the realistic thickness (1:50 approved: 11 mm). Standing contacts are exact.
3. **Counts.** The cat keeps 29 solids at 1:100 and 1:200 and 27 at 1:500 (16 of them one hose per leg and tail bone), the car 15 at 1:500 (two lids,
   four tyres, four hubs on their own bones): the "fewer parts" of the rule is bounded by the rig; the scale rules say so.
4. **Faceted hoses at 1:500.** The kernel tessellates by paper chord, so the bent neck of the lamp and the cat's hoses show facets when a 1:500
   picture is magnified 30 times; at paper size they do not.
5. **1:50 left as approved**, so two things differ from the coarser scales: the car hatch at 1:50 opens in the elevation only (flat shapes), and the
   chair's plan at 1:50 has no legs (tilted pose 15.6 %). Both would be fixed by re-authoring them as at 1:100 (not part of this chunk: 1:50 must not change).
6. The adult's single nose dot reads like one eye in the front view at 1:500; kept, because the rule keeps the nose as the last face mark and it gives
   the figure its direction in elevation and plan.

No registry change is needed beyond the pens and `look.outline.scales` the coordinator already added (issue 1 is a new request).
