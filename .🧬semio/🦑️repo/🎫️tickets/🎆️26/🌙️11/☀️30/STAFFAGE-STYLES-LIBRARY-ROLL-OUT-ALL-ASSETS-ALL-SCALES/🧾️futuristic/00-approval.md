# 🧾️ Futuristic · Chunk 00-approval (1:100, 1:200, 1:500 of the approval set)

Worker `futuristic-a`. The six approved futuristic renditions now carry `representations` and `volumes` at 1:100, 1:200 and 1:500 (the cat at 1:100
and 1:200 only). Their 1:50 is untouched (compared with `HEAD`: 2D and 3D identical for all six). Scale rules: `T2/🎚️futuristic-scale-rules.md`.

## Result

Shapes are elevation / front / plan. Envelope 2D is the default pose per view, "worst pose" the largest edge deviation over every pose and view;
envelope 3D is the rest box per axis; silhouette is the edge deviation of the 3D body against the 2D drawing per view. Tolerance 6 %.

| Asset | Scale | Shapes | Solids | Envelope 2D | Worst pose | Envelope 3D | Silhouette 3D vs 2D |
|---|---|---|---|---|---|---|---|
| street-lamp | 1:100 | 15 / 15 / 7 | 23 | 0.0 / 0.0 / 0.0 % | 0.0 % | 1.0 / 0.0 / 0.3 % | 0.7 / 2.0 / 2.0 % |
| | 1:200 | 11 / 10 / 6 | 15 | 0.0 / 0.0 / 0.0 % | 0.0 % | 2.0 / 0.0 / 0.7 % | 1.4 / 4.0 / 4.0 % (before the light band was pulled in to 10 mm; now ≤ 2 %) |
| | 1:500 | 5 / 4 / 4 | 7 | 0.0 / 0.0 / 0.0 % | 0.1 % | 0.0 / 0.0 / 0.0 % | 0.0 / 0.0 / 0.0 % |
| cafe-chair | 1:100 | 7 / 12 / 11 | 13 | 0.1 / 1.9 / 1.9 % | 2.0 % (tilted-on-two-legs) | 0.5 / 0.6 / 1.2 % | 1.2 / 0.5 / 1.2 % |
| | 1:200 | 6 / 11 / 8 | 12 | 2.7 / 1.9 / 2.7 % | 2.7 % (pulled-out) | 0.5 / 0.4 / 0.5 % | 0.6 / 0.2 / 1.9 % |
| | 1:500 | 4 / 6 / 6 | 6 | 1.4 / 0.7 / 0.1 % | 6.0 % (tilted-on-two-legs, plan) | 1.3 / 0.3 / 0.5 % | 0.0 / 0.7 / 0.0 % |
| city-car | 1:100 | 19 / 18 / 18 | 58 | 0.4 / 0.0 / 0.4 % | 4.6 % (hatch-open) | 0.0 / 0.1 / 0.3 % | 0.3 / 0.0 / 0.3 % |
| | 1:200 | 10 / 16 / 13 | 28 | 0.4 / 0.0 / 0.4 % | 4.6 % (hatch-open) | 0.0 / 0.4 / 0.6 % | 0.5 / 0.5 / 0.3 % |
| | 1:500 | 7 / 10 / 11 | 20 | 0.4 / 0.0 / 0.4 % | 1.4 % (braking-nose-down) | 0.0 / 0.4 / 0.4 % | 0.4 / 0.4 / 0.0 % |
| standing-adult | 1:100 | 32 / 32 / 27 | 39 | 1.3 / 0.4 / 1.3 % | 5.1 % (arms-crossed, front) | 0.9 / 0.2 / 2.7 % | 1.9 / 0.7 / 1.9 % |
| | 1:200 | 21 / 21 / 21 | 23 | 2.6 / 0.2 / 2.6 % | 4.4 % (pointing, plan) | 0.9 / 0.2 / 1.6 % | 0.0 / 0.4 / 0.4 % |
| | 1:500 | 14 / 14 / 14 | 14 | 3.0 / 4.2 / 4.2 % | 4.2 % (relaxed, front) | 1.1 / 0.2 / 2.1 % | 0.0 / 0.1 / 0.1 % |
| domestic-cat | 1:100 | 35 / 32 / 35 | 41 | 0.0 / 0.3 / 0.3 % | 4.9 % (sitting-tail-wrapped) | 0.4 / 0.0 / 0.0 % | 0.0 / 0.8 / 0.8 % |
| | 1:200 | 27 / 27 / 27 | 27 | 0.7 / 1.5 / 1.5 % | 4.6 % (sitting-tail-wrapped) | 2.8 / 0.2 / 0.4 % | 0.0 / 0.5 / 0.0 % |
| | 1:500 | none | none | the realistic cat is `unavailable` at 1:500 (below printable feature), so the style is too | | | |
| apple-tree | 1:100 | 43 / 40 / 31 | 67 | 1.4 / 1.5 / 1.4 % | 2.7 % (gale-windfall) | 1.4 / 0.4 / 1.5 % | 0.2 / 0.4 / 0.0 % |
| | 1:200 | 24 / 23 / 17 | 42 | 1.7 / 0.2 / 1.7 % | 4.3 % (gale-windfall) | 0.2 / 0.5 / 1.6 % | 0.4 / 0.5 / 0.0 % |
| | 1:500 | 7 / 7 / 6 | 11 | 0.7 / 0.9 / 0.9 % | 1.2 % (gale-windfall) | 0.9 / 0.7 / 0.3 % | 0.0 / 0.0 / 0.0 % |

For comparison 1:50: lamp 20 / 19 / 11 and 35 solids, chair 8 / 14 / 14 and 18, car 29 / 19 / 21 and 87, adult 52 / 52 / 43 and 78, cat 41 / 35 / 37 and 55,
tree 68 / 60 / 46 and 122.

Validation: style schema (ajv) and `validateRendition` clean for all six files at every scale (`sh 🧰️futuristic/🧰️run.sh ./🧰️check.ts --poses`);
`T2/🧰️check-styles-all.ts --style futuristic --asset <the six>`: 6 renditions, 23 scales, no rendition problem (the 7 problems it prints are
manifest rows of other assets, the coordinator's). Rig: every shape and solid is bound to a bone of the asset; checked in 3D (volume and style
validators ok, envelope inside 6 %): adult `arms-crossed` 1:100 (5.9 %), `pointing` 1:200 (3.3 %), clip `fanning` at 0.5 s 1:500 (5.2 %); cat
`sitting-tail-wrapped` 1:100 (3.9 %) and 1:200 (3.3 %), clip `walk-cycle` at 0.3 s 1:200 (2.8 %); car `hatch-open` 1:200 (4.6 %), clip `drive-by` at
3 s 1:500 (0.4 %); tree `gale-windfall` 1:500 (1.2 %), clip `gust` at 1 s 1:100 (1.6 %); chair `tilted-on-two-legs` 1:200 (1.3 %); lamp clip
`pole-sway-in-gust` at 0.5 s 1:500 (0.0 %). All 2D sheets (light and dark, real depiction with the style paint) and all 3D contact sheets were looked at.

## What was built

- **street-lamp**: 1:100 plinth with service strip, sleeve, three shaft plates on the core under one light line, cap with beacon, gusset, beam, hovering
  blade with emitter and fin. 1:200 plinth, dark sleeve, one tapered shaft with light line, cap, gusset, beam, blade, emitter, fin as a filled strip.
  1:500 plinth, one shaft, beam, wedge blade hovering 0.15 m clear over a white emitter band.
- **cafe-chair**: 1:100 strut legs, seat slab with magenta edge light, one shield whose cyan slot is the former gap of the split shield, two light bars.
  1:200 legs, seat wrapped by a magenta band, back of post stubs and shield with slot, one light bar under the seat middle. 1:500 leg plates, a leaning
  back plate with chamfered shoulders and the seat slab itself as the cyan light.
- **city-car**: 1:100 hull, sill with under-glow, scan-lined canopy with pillar, belt light, door seams, flank line, light bars, bonnet, hatch, rings with
  rotor. 1:200 hull, plain canopy, belt light, magenta flank strip, head-light bar, dark bonnet and hatch, open rings. 1:500 hull with arches, canopy,
  bonnet, hatch, magenta flank band, wheels that are nothing but cyan light rings.
- **standing-adult**: 1:100 one shell per limb segment with open knees, pauldrons, gauntlets with cyan band, hand wedges, abdomen plate, chest shell
  with chevron, seams and spine light, helmet with visor, shin lights, boots, companion shard. 1:200 one plate per limb bone, trunk shell, magenta chest
  node, helmet with visor band, gauntlet bands, shard. 1:500 dark helmet with cyan visor band, trunk shell, arm and forearm plates, leg plates, boots.
- **domestic-cat**: 1:100 rump, loin and chest shell under two spine lights, shields, strut legs on every leg bone, wedge head with visor, flank light,
  four tail segments and a magenta tip hovering 36 mm free. 1:200 hindbody and chest shell with a cyan spine ridge, three plates a leg, head with visor
  band, strut tail with hovering tip.
- **apple-tree**: 1:100 pad, pylon in two plates with one light line, fork light, eight struts, nine crystals in two depths (hologram ones scan-lined
  with a facet seam, belts in 3D), seven fruit gems, six loose shards, top ring. 1:200 pad, one trunk plate, leader, four struts, seven crystals (one per
  foliage bone), three fruit, three loose shards, top ring. 1:500 pad, pylon, leader, a dark keel under one hologram crystal with a cyan belt and one
  magenta fruit gem, all on root plate, trunk and leader like the realistic crown of that scale.

## Files

| What | Where |
|---|---|
| Renditions (scales added) | `S/🗂️catalog/{👤️humans/standing-adult, 🌳️vegetation/apple-tree, 🐕️animals/domestic-cat, 🛋️furniture/cafe-chair, 🚜️vehicles/city-car, 🪑️objects/street-lamp}/🎭️styles/futuristic/🔣️.json` |
| Scale rules | `T2/🎚️futuristic-scale-rules.md` |
| Scale-aware bench (extends the 1:50 board and bench of T1; writes one scale of one part, refuses to change any other) | `T2/🧰️futuristic/🧰️board.ts` |
| The hand drawings and models (literal numbers, one function per scale) | `T2/🧰️futuristic/{street-lamp, cafe-chair, city-car, standing-adult, domestic-cat, apple-tree}.ts` |
| Write / check / look | `T2/🧰️futuristic/{🧰️atelier.ts, 🧰️check.ts, 🧰️look.sh, 🧰️sheet.sh, 🖼️render.ts, 🛰️inspect.ts, 🧰️run.sh, 🧰️pens.ts}` |

## Registry

The pens proposed in the scale rules for 1:100, 1:200 and 1:500 are in the registry (coordinator). No further registry change needed. `🧰️pens.ts`
only completes the style in memory if the registry should lack a scale.

## Open issues

- **Counts above the targets of the rules**: lamp, chair, car front and plan are sparse at 1:50 already; the cat cannot go below one plate per bone.
  The rules say so now (section 5a).
- **Chair 1:500, `tilted-on-two-legs`, plan**: 6.0 %, exactly the tolerance: the leg plates are 115 mm thick instead of 22 mm so they print.
- **One plane per module at 1:200 and 1:500**: helmet and trunk of the adult, trunk and head of the cat are cut in the side view and are rectangles in
  front and plan; the 2D drawings show these rectangles honestly. The adult's arms are bodies of revolution and therefore circles in plan (as at 1:50).
- **Adult 1:200 plan**: the visor is drawn as a slab on the helmet front; in 3D it is a band through the helmet that stands 5 mm proud, so from above
  only its rim shows. Interior only, the silhouette agrees.
- **Hovering parts** float free by design at every scale (lamp blade, light bars, shard, tail tip, loose shards, top ring).
- **Cat 1:200 in `sitting-tail-wrapped`**: lowest point −6 mm (realistic −4 mm) after slimming the tail to 30 mm and shaving the hind foot at the heel.
- **Tree 1:500 light mode**: the cyan belt (0.16 m = 0.32 mm) is mostly covered by its own ink outline; it glows properly in dark mode.
- **Glow outline at 1:500**: the three stacked glow strokes are wide against a 2–3 mm figure; a per-scale `paint.outline.factor` would sharpen the
  small glyphs (engine / registry, not needed for validity).
- The manifest rows are the coordinator's (not touched).
