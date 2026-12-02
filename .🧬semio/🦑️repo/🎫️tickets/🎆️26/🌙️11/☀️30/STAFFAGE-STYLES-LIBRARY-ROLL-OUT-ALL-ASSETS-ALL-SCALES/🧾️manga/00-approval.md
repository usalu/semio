# 🧾️ Manga · chunk 00-approval (worker manga-a)

Scales 1:100, 1:200, 1:500 added to the six approved manga renditions; their 1:50 is untouched (the author tool re-dumps the file byte-identically and only replaces the scales a sheet lists).
`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T2` = this ticket.

## Files

- Renditions: `S/🗂️catalog/{👤️humans/standing-adult,🌳️vegetation/apple-tree,🐕️animals/domestic-cat,🛋️furniture/cafe-chair,🚜️vehicles/city-car,🪑️objects/street-lamp}/🎭️styles/manga/🔣️.json`
- Hand-typed sheets (2D `draw(a, scale)` and 3D `model(m, scale)`, literal numbers): `T2/🧰️manga/{standing-adult,apple-tree,domestic-cat,cafe-chair,city-car,street-lamp}.py`
- Tools: `T2/🧰️manga/author.py` (serialiser, any asset, any scale), `T2/🧰️manga/eval.ts` (rig frames, lift and realistic envelopes per scale), `T2/🧰️manga/look.ts` (ajv schema + `validateRendition` + envelope/silhouette numbers + contact sheet through the real engine, poses and clips)
- Rules: `T2/🎚️manga-scale-rules.md`

Rebuild one asset: `python3 T2/🧰️manga/author.py <category>/<slug>` then `repo capacity run --memory=1500 --cpu=1 -- <bun> T2/🧰️manga/look.ts --asset <category>/<slug>`.

## Per asset

Shapes = elevation / front / plan. Envelope 2D = worst edge per view against the realistic drawing of the same scale (default pose); 3D = left / up / ahead against the realistic body of the same scale at rest; silhouette = 3D box against the 2D drawing at rest (elevation / front / plan). Tolerance 5 %.

| Asset | Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette 3D vs 2D | What it is |
|---|---|---|---|---|---|---|---|
| standing-adult | 100 | 40 / 44 / 21 | 54 | 1.5 / 2.0 / 2.0 % | 2.5 / 1.8 / 0.1 % | 0.1 / 2.1 / 2.1 % | hair of 9 big spikes + 3 fringe spikes with white zigzag, black eye under a lash, 20 % shadow plane on the white hoodie, black hem band and cuffs, 50 % jeans with black shadow plane, mitten hands with thumb |
| | 200 | 19 / 20 / 16 | 26 | 2.6 / 1.3 / 2.6 % | 2.5 / 1.8 / 0.2 % | 0.1 / 2.1 / 2.1 % | 5 to 6 spikes, eye as one black dash (3D: one eye band), hoodie one shape on `torso`, hand one wedge on `hand`, far leg black |
| | 500 | 17 / 17 / 15 | 20 | 1.8 / 1.3 / 1.3 % | 0.7 / 1.8 / 0.1 % | 1.1 / 2.1 / 2.1 % | 3-spike black hair cap, white face wedge and hoodie, black legs and feet |
| apple-tree | 100 | 43 / 33 / 18 | 40 | 0.1 / 0.1 / 1.7 % | 0.5 / 0.1 / 1.0 % | 1.0 / 0.5 / 1.6 % | seven scalloped masses with half the bumps, 20 % on the turned-away side, 50 % core, black undersides, 7 apples, jagged trunk shadow; 3D 14 lobes |
| | 200 | 23 / 18 / 11 | 23 | 0.4 / 0.2 / 1.6 % | 2.6 / 0.4 / 1.0 % | 1.0 / 2.7 / 1.5 % | plain scallops, tone only right of the leader, black leader and limb strokes, 3 apples; 3D 8 lobes |
| | 500 | 4 / 4 / 2 | 8 | 0.7 / 1.2 / 2.0 % | 0.8 / 0.1 / 0.5 % | 1.1 / 2.0 / 2.7 % | one 13-cusp crown on `ld` with a 20 % right third and black underside, black trunk wedge; 3D 5 lobes |
| domestic-cat | 100 | 39 / 39 / 41 | 45 | 0.2 / 0.6 / 1.3 % | 1.6 / 0.1 / 0.6 % | 0.4 / 2.0 / 2.0 % | white tabby, 3 back stripes, 2-spike ruff, cheek tufts, black almond eye; far legs and far ear black; contour pen halved (`penMm` 0.09) |
| | 200 | 25 / 25 / 23 | 25 | 0.7 / 1.2 / 1.2 % | 1.2 / 0.3 / 0.5 % | 0.4 / 0.8 / 0.8 % | white trunk and head on black leg strokes, black tail and ears, eye dot |
| | 500 | none | none | | | | the asset's own 1:500 representation is `unavailable` (below printable feature), so the rendition offers none (`validateRendition` would raise `style-range-invalid`) |
| cafe-chair | 100 | 8 / 11 / 6 | 15 | 0.5 / 1.2 / 1.2 % | 0.2 / 0.6 / 0.1 % | 0.0 / 0.0 / 0.0 % | tubes as black strokes, 20 % timber, black band under each slat, black apron |
| | 200 | 5 / 7 / 3 | 12 | 2.5 / 1.2 / 2.5 % | 0.2 / 0.6 / 0.2 % | 0.0 / 0.0 / 0.0 % | one black seat band, white upper slat with black lower band, 20 % seat in plan |
| | 500 | 4 / 6 / 3 | 8 | 0.5 / 1.2 / 1.2 % | 0.2 / 0.6 / 0.5 % | 0.0 / 0.0 / 0.0 % | black sign with a white back slab |
| city-car | 100 | 26 / 15 / 12 | 39 | 0.1 / 0.0 / 0.4 % | 0.0 / 0.1 / 0.2 % | 0.1 / 0.0 / 0.1 % | 20 % lower body, 8-sided black arches, one glint per pane, star wheels, bonnet and hatch on their bones |
| | 200 | 13 / 11 / 9 | 25 | 0.0 / 0.0 / 0.0 % | 0.0 / 0.1 / 0.1 % | 0.6 / 0.6 / 0.1 % | faceted outline, one glass band whose glint stands for the pillar, 6-sided arches, hub dots |
| | 500 | 8 / 9 / 8 | 12 | 0.0 / 0.0 / 0.0 % | 0.0 / 0.0 / 0.0 % | 0.0 / 0.0 / 0.0 % | white wedge, black glass band, black base band, black wheel discs |
| street-lamp | 100 | 12 / 11 / 9 | 13 | 0.7 / 0.0 / 0.1 % | 0.3 / 0.0 / 0.0 % | 0.7 / 0.3 / 0.3 % | white mast with plain black shadow plane, black fittings, two-plane luminaire with lens stroke |
| | 200 | 8 / 6 / 7 | 9 | 0.0 / 0.0 / 0.0 % | 0.6 / 0.0 / 0.0 % | 0.0 / 0.6 / 0.6 % | one flared mast outline split into light and black, angular luminaire |
| | 500 | 5 / 4 / 5 | 4 | 0.0 / 0.0 / 0.0 % | 0.0 / 0.0 / 0.0 % | 0.0 / 0.0 / 0.0 % | mast as one black stroke at true taper, white luminaire |

## Checks

- Style schema (ajv) and `validateRendition` (bones, swatches, materials, kernel volume validators, 2D and 3D envelope, key sets): **schema ok, 0 issues for all six files**, with the registry as it is now (it has pens for 50, 100, 200, 500).
- Looked at the contact sheet of every asset at every scale (2D elevation, front, plan and the styled axonometric body from two cameras, through the real `evaluate` + `depict` with the manga styling), iterated: spline overshoot at the car bumpers (was 6.6 %), hair cone radii (top was 1.77 m), 1:200 cat stripes removed (they filled the 0.5 mm trunk), 1:500 car plan tone removed, 1:500 lamp slab shadow plates removed.
- Rig, pose and clip looked at (shapes and solids follow, nothing detaches): adult `pointing` (1:100, 1:500) and clip `fanning` @0.4 s (1:200); cat `sitting-tail-wrapped` (1:100, 1:200) and `walk-cycle` @0.3 s (1:200); tree `gale-windfall` (1:200, 1:500) and `gust` @0.5 s (1:100); car `bonnet-open` (1:100, 1:500) and `park-and-open-hatch` @3 s (1:200); chair `tip-back` @0.5 s (1:200); lamp `pole-sway-in-gust` @0.5 s (1:100).

## Open issues

1. **Ink hull at small scales (registry/engine, not mine to change).** `look.outline.widthMm` is 0.25 mm of paper at every scale: 25 mm in life at 1:100, 50 mm at 1:200, 125 mm at 1:500. Slender bodies (cat, chair, adult at 1:500) turn into black blobs in the axonometric view and the stage; the bodies are modelled so that this still reads as a silhouette (black members, no proud shadow plates at 1:500). Proposal for the coordinator: a per-scale outline, e.g. `look.outline.widthMm` 0.25 / 0.18 / 0.12 / 0.08 for 50 / 100 / 200 / 500.
2. **Cat 1:500** does not exist in any style until the realistic asset draws one.
3. **Depth cues of the side drawing are 2D only** (as at 1:50): the black far legs of the cat and of the adult are white or toned in 3D.
4. Front-view limbs of the 1:200 cat are black lofts; near thigh and trunk carry the same region but the engine still draws the seam between bones.
5. Simple assets keep more than the 45–60 % of shapes the rule table names (lamp, chair: they were already minimal); articulated assets keep one shape per drawn bone. Both exceptions are now written into the scale rules.
