# 🧾️ Retro, Chunk `00-approval` (worker `retro-a`)

Scales 1:100, 1:200 and 1:500 of the six approved retro renditions. `S` = `🎓️teaching/🏛️architecture/🧍️staffage`. The 1:50 content of all six files is
unchanged (checked against git `HEAD`: `representations["50"]`, `volumes["50"]` and `provenance` equal). Rules: `../🎚️retro-scale-rules.md` (written with this chunk).

## Result

2D shapes are elevation / front / plan. Envelope 2D = largest edge deviation per view against the realistic drawing of the same scale (default pose),
3D = largest per-axis deviation of the body at rest; tolerance 0.1. Silhouette = edge deviation of the posed 3D body against the retro 2D drawing
(elevation / front / plan, default pose).

| Asset | Scale | Shapes | Solids | Envelope 2D | Envelope 3D | Silhouette 3D on 2D |
|---|---|---|---|---|---|---|
| standing-adult | 1:100 | 23 / 25 / 22 | 26 | 2.3 % | 3.7 % | 0.1 / 0.1 / 0.0 % |
| | 1:200 | 16 / 17 / 17 | 18 | 2.6 % | 3.2 % | 0.1 / 0.1 / 0.0 % |
| | 1:500 | 14 / 14 / 14 | 14 | 2.5 % | 1.4 % | 0.1 / 0.1 / 0.0 % |
| apple-tree | 1:100 | 30 / 30 / 27 | 30 | 0.2 % | 0.1 % | 0.1 / 0.1 / 0.1 % |
| | 1:200 | 16 / 16 / 15 | 16 | 0.4 % | 0.4 % | 0.1 / 0.3 / 0.3 % |
| | 1:500 | 4 / 4 / 4 | 4 | 0.9 % | 0.7 % | 0.3 / 0.6 / 0.5 % |
| domestic-cat | 1:100 | 36 / 34 / 34 | 37 | 5.6 % (width) | 5.1 % | 0.1 / 0.2 / 0.1 % |
| | 1:200 | 25 / 23 / 25 | 25 | 6.9 % (width) | 5.1 % | 0.0 / 0.1 / 0.0 % |
| | 1:500 | none (asset draws no 1:500) | 23 | — | 6.5 % | — |
| cafe-chair | 1:100 | 6 / 8 / 8 | 11 | 2.1 % | 0.5 % | 0.7 / 0.7 / 0.3 % |
| | 1:200 | 6 / 8 / 8 | 11 | 4.1 % | 1.3 % | 0.5 / 0.5 / 0.1 % |
| | 1:500 | 5 / 7 / 6 | 7 | 1.9 % | 1.5 % | 0.0 / 1.2 / 0.0 % |
| city-car | 1:100 | 20 / 16 / 16 | 31 | 0.5 % | 1.9 % | 0.3 / 1.3 / 1.3 % |
| | 1:200 | 15 / 14 / 15 | 24 | 0.6 % | 2.0 % | 0.0 / 1.4 / 1.4 % |
| | 1:500 | 9 / 9 / 9 | 15 | 1.0 % | 0.3 % | 1.0 / 0.3 / 0.3 % |
| street-lamp | 1:100 | 9 / 8 / 5 | 8 | 0.0 % | 0.0 % | 0.0 / 0.0 / 0.0 % |
| | 1:200 | 7 / 7 / 5 | 7 | 0.1 % | 0.0 % | 0.1 / 0.1 / 0.0 % |
| | 1:500 | 5 / 5 / 5 | 5 | 0.0 % | 0.0 % | 0.0 / 0.0 / 0.0 % |

For comparison the approved 1:50: adult 26 / 28 / 24 and 29 solids, tree 46 / 42 / 41 and 48, cat 41 / 41 / 37 and 48, chair 7 / 11 / 9 and 14, car 24 / 17 / 16 and 43, lamp 10 / 9 / 6 and 9.

Validation (all 23 scale entries of the six files): `T2/🧰️check-styles-all.ts --style retro --asset …` no rendition problem (its one line is the manifest row of
another worker's new asset), `T2/🧰️check-volumes.ts` "volumes: all valid (6 files)", `T1/🧰️retro-validate.ts` (ajv against the style schema + `validateStyle` +
`validateRendition`) "schema ok issues none" for the registry and all six files.

## What was built

- **street-lamp** — 1:100 needle mast with sleeve, mustard band, finial, boomerang with its eye, saucer and lens (the plinth is one trapezoid, the saucer an oval in plan
  like the 3D body). 1:200 sleeve and band merged into one dark collar, boomerang as eight straight cuts without eye, lens a trapezoid. 1:500 needle (250 to 100 mm),
  foot, boomerang (120 mm), finial dot (200 mm), saucer as a double cone. 3D: turned mast and collars, plate bracket (real hole at 1:100), turned saucer.
- **cafe-chair** — 1:100 four splayed tapers (42 to 20 mm), stretchers, bevelled pad, kidney of two lobes turned 8° each, two posts. 1:200 the same parts at the printable
  minimum (legs 54 to 36 mm, shell 36 mm), kidney as twelve straight cuts. 1:500 pad slab, flat kidney plate on one wedge (the two posts merged), legs 100 to 80 mm under the pad.
  The elevation draws the back as the bent shell the 3D body is (at 1:50 this was an open issue: a thin sliver against a 4 cm wrap).
- **apple-tree** — 1:100 seven ovals (cores with `shade`), full skeleton without spurs, eight apples of 0.26 m, three leaves. 1:200 five ovals (cores merged, the two low ovals
  grown to 3.4 × 5.4 m so the crown outline holds), trunk and flare as one taper, leader, four limbs, five apples of 0.32 m. 1:500 three stacked ovals (teal, mustard, teal) on
  `ld` (the bone the realistic 1:500 crown rides on) over one tapered trunk. Apples and leaves are set in the side view and pushed onto the skin of their ball, as at 1:50.
- **city-car** — 1:100 hull with arches and fins, cabin, two side windows, door line (the one open stroke), flash, lamps, bullet bumpers, grille oval, whitewall wheels, lids
  on their hinges. 1:200 one band of glass, no door line, grille, whitewall or tailgate window, straight-cut outlines. 1:500 hull with the fin in its outline, cabin with a glass
  band, plain wheels with a mustard dot, lids 80 mm thick. 3D: hull loft of 9 / 7 / 6 stations, canopy, roof, fins, lamps, one-piece ellipsoid bumpers, dark arch discs (not at 1:500).
- **standing-adult** — 1:100 all limb tapers, mitten hands, socks, shoe and toe, wedge torso, hips, neck, collar, tie, head with the nose in its outline, one hair cap, eye dots.
  1:200 no socks, neck, collar or eyes; shoe and toe one wedge on `foot`; small cream mittens; tie as a 70 mm sliver (the one accent). 1:500 torso wedge, hips, eight limb tapers
  (none under 80 mm, the hand is the rounded end of the forearm), shoe wedges, head and hair cap.
- **domestic-cat** — 1:100 four trunk lofts, 18 limb spindles with cream paws, five tail spindles with the dark tip, wedge head, ears, almond eye, bib, muzzle, three saddle
  stripes. 1:200 two trunk bodies and neck on the bones the realistic 1:200 draws (`lumbar`, `thorax-b`), three segments per leg reaching the ground (36 to 40 mm), two stripes,
  two inks. 1:500: the asset's drawing is `unavailable` (1.5 mm on paper), so only `volumes["500"]` exists: 23 solids on the bones of the realistic 1:500 body, last two tail
  segments dark. The 3D stripes are hoops that surface from the back to the middle of the flank (at 1:50 only a 2.5 mm strip on the back).

Every part is one ink variant in all views and in 3D. Halftone remains only on the tree crowns (all scales) and the car hull (1:100, 1:200); everything else uses the solid
twins (`teal-flat`, `burnt-orange-flat`, `mustard-flat`), because a 0.4 mm screen on parts under 3 mm prints as freckles and the 0.22 mm misregister would tear small figures apart.
Assets under 10 mm on paper state `penMm` 0.1, under 4 mm 0.07 (chair, adult and cat at 1:200, chair, adult and car at 1:500, cat at 1:100): the registry body pen of 0.2 to 0.26 mm closes them in the line views.

## Poses and clips looked at (all three scales each)

| Asset | Poses (contact sheet read) | Poses and clips (numbers only) | Largest silhouette deviation |
|---|---|---|---|
| standing-adult | `relaxed`, `pointing` | `arms-crossed`, clip `shiver` 0.4 s | 4.1 % (plan, shiver at 1:500) |
| apple-tree | `summer-fruit-set` | `gale-windfall`, clip `gust` 3 s | 0.6 % |
| domestic-cat | `standing-alert`, `sitting-tail-wrapped` | `stretch-deep`, clip `walk-cycle` 0.3 s | 0.2 % |
| cafe-chair | `upright-empty`, `tilted-on-two-legs` | clip `tip-back` 1.5 s | 4.5 % (plan when tilted: plan shapes are flat) |
| city-car | `parked`, `hatch-open` | `bonnet-open`, clip `drive-by` 2 s | 1.4 % |
| street-lamp | `dusk-off` | — | 0.1 % |

Nothing detached or exploded. A first version of the chair left out the rear legs in the front view and the legs in plan where they are hidden at rest; the tilted pose showed
10 to 16 % deviation, so every part is now drawn in all three views (rule added to the scale rules).

## Tools written (kept, `T2/🧰️retro/`)

`board.py` (drawing board and workbench for any scale; `write()` sets only `representations[scale]` / `volumes[scale]`, the rest of the file stays byte-identical: checked by a
round trip), `rest.ts` (rest frames and realistic boxes per scale), `proof.ts` (validators, 2D proof through `evaluate` / `depict` / `writeSvg`, axonometric views, 3D on 2D
silhouettes, one contact PNG per asset), and one script per asset with every number set by hand per scale: `street-lamp.py`, `cafe-chair.py`, `apple-tree.py`, `city-car.py`,
`standing-adult.py`, `domestic-cat.py`.

## Registry

Asked for and applied by the coordinator during the chunk: `teal-flat`, `burnt-orange-flat`. The pens of 1:100, 1:200 and 1:500 are the engine proposal (body 0.26 / 0.23 / 0.2);
they are heavier than the retro line wants at small sizes, which is why small assets state `penMm`. A lighter set (body 0.22 / 0.18 / 0.13, detail 0.16 / 0.13 / 0.1,
texture and glazing 0.1 / 0.09 / 0.07, ground 0.3 / 0.25 / 0.18) would make most of these overrides unnecessary; not required.

## Open issues

- Shape counts of the jointed figures stay above the targets of the rules (adult 1:500 54 %, cat 1:200 60 % of 1:50): one shape per bone the realistic scale still moves.
- Car: the arches are cut in the 2D hull and are dark discs on the uncut 3D hull (as at 1:50); in the front view the bonnet plate is a key-lined box on the hull.
- Cat: stripes are not drawn in the front view (hidden behind chest and head at rest, as at 1:50); width 5 to 7 % over the realistic box because of the thigh spindles (as at 1:50).
- Flat plan and front shapes do not foreshorten when the chair tilts or the adult leans (4 % at most); the turned and lofted parts do.
- The cat's 1:500 body could only be looked at by laying it over the 1:200 drawing (`T2/🧰️styled-model-preview.ts --rendition`), since nothing evaluates at an undrawn scale.
- Clips were checked at one instant each.
