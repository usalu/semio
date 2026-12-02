# 🎚️ Retro: Scale Rules

How the retro hand generalises from 1:50 to 1:100, 1:200 and 1:500. Written by `retro-a` (chunk `00-approval`) from the six approved renditions
(`T1/🧾️retro-modelling-report.md`, `T1/🧾️retro-volumes-report.md`) and the realistic generalisation of the same assets. Binding for every retro worker.

One sentence: **the print gets coarser, the cut-out stays.** A retro figure is a paper cut-out of a few spot colours; at a smaller scale the
scissors get bigger, never the idea. Tapers, wedges, kidneys, boomerangs, lollipops and fins survive to 1:500; faces, buttons, stars and dots do not.

## 0. Registry (`S/🗂️catalog/🎭️styles/retro/🔣️.json`)

Pens for 1:100, 1:200 and 1:500 are in the registry (body 0.26 / 0.23 / 0.2, detail 0.18 / 0.16 / 0.1 (1:500 thinned by the coordinator so heads do not print as dots), texture 0.12 / 0.11 / 0.1, glazing 0.12 / 0.11 / 0.1,
ground 0.35 / 0.3 / 0.25); no pen is `null`, so the `detail` key line and the `texture` colour marks exist at every scale.

**Request to the coordinator (still open): two flat twins**, same inks as their treated twins, like the existing `mustard-flat`:

```json
"teal-flat":         { "title": { "en": "Teal, solid", "de": "Petrol, Vollton" },                 "light": "#1c8582", "dark": "#2e9f9a", "treated": false },
"burnt-orange-flat": { "title": { "en": "Burnt orange, solid", "de": "Gebranntorange, Vollton" }, "light": "#cb5422", "dark": "#dd6a36", "treated": false }
```

Tones: `teal-flat` 0.4, `burnt-orange-flat` 0.5. Until they are in the registry a shape that names them raises `style-swatch-unknown` in the
catalog checks; `T2/🧰️retro/proof.ts` adds exactly these two in memory (it prints `registry: patched in memory (…)`) so work never waits.

Why: halftone screen (0.4 mm) and misregister (0.22 mm) are paper millimetres at every scale. At 1:500 a slip of 0.22 mm is 11 cm of the model and a
0.4 mm screen puts two freckles on a torso. `treated` is per swatch, so small shapes need the solid twin of their ink.

## 1. What never changes (all scales)

| Rule | Value |
|---|---|
| Palette | cream 0.92, mustard 0.68, burnt-orange 0.5, teal 0.4, brown-black 0.1 (tone = luminance). Brown-black is structure (legs, trunks, shoes, tyres, hair, frames), teal and burnt orange are the big masses, mustard is the accent, cream is skin, highlight, bumper, paw |
| Roles | `body` colour mass (no key line in solid views) · `detail` key line, only where a shape would be lost: cream on paper, a part on its own colour, open strokes · `glazing` glass, flat · `texture` colour-only marking (vanishes from line views) |
| Proportion | everything that carries tapers (thick at the joint or top, thin at the floor or tip, about one third); torsos are inverted wedges; crowns are discs; backs are kidneys; brackets are boomerangs; cars have fins |
| Rig | every shape and solid on the bone it rides on; a limb that bends keeps one taper per bone at every scale; the same id in all three views; **a part is drawn in all three views even where it is hidden at rest** (rear legs behind front legs, legs under a seat): a tilt or a step reveals it, and the 3D body shows it |
| Envelope | 0.1 per view and per axis against the realistic drawing and body **of the same scale** |
| `validRange` | the asset's own range of that scale. A scale the asset does not draw (`status` not `authored`, e.g. the cat at 1:500) gets **no** `representations` entry; where the asset still has an authored `volumes` body at that scale the rendition gets `volumes[scale]` alone (3D only, `Bench` without `Atelier`), built by the 1:500 column without the print minimum of 80 mm: carriers about 50 mm, since nothing prints |
| 3D look | unlit flat spot colours, no outline, no print effects; the 3D body is the 2D cut-out in the round |

## 2. The ladder

Paper sizes: 1 m is 20 mm at 1:50, 10 mm at 1:100, 5 mm at 1:200, 2 mm at 1:500.

| | 1:50 full print | 1:100 poster | 1:200 stencil | 1:500 pictogram |
|---|---|---|---|---|
| Smallest drawn feature (real size) | 10 mm | 30 mm | 50 mm | 100 mm |
| Thin carriers are thickened to at least (real) | as drawn | 20 mm | 36 mm | 80 mm |
| Shapes per view against retro 1:50 (targets for what is not rig: a jointed figure keeps one shape per bone the realistic scale still moves, so people and animals stay above them) | 100 % | 60–75 % | 30–45 % | 10–25 % |
| Solids against retro 1:50 | 100 % | 60–75 % | 30–45 % | 10–25 % |
| Curve points (`bez` n, `blob` n, `arc` n); a curve longer than 10 mm on paper keeps a point about every 1.5 mm at any scale (tree crowns: `arc` n 16–18 at 1:500) | 6–12 / 5–7 / 28–36 | 5–8 / 4–5 / 20–24 | 3–5 / straight cuts / 12–16 | straight cuts / 8–10 |
| Loft sections, `fine` | up to 12, fine 3–4 | up to 9, fine 2 | up to 7, fine 1 | up to 6, fine 1 |
| Inks per asset (besides cream) | 4 | 4 | 3 | 2–3 |
| Halftone (treated swatch): only a part whose **smallest** extent in the three views is at least 3 mm on paper; one decision per part for all views and the 3D body | every part that carries a screen (as approved) | parts at least 0.3 m deep: tree crowns, car hulls, table tops seen broad and thick; never a person, a chair, a mast | at least 0.6 m deep: crowns, car hulls | at least 1.5 m deep: tree crowns, buildings |
| `shade` / `rule` hatch | yes | `shade` only, on shapes of at least 3 mm on paper | none | none |
| Open strokes (welt, mouth, wiper, whisker) | yes, `penMm` 0.13 | one per asset at most, `penMm` 0.1 | none | none |
| `penMm` of every shape (constructor `pen`), by the paper size of the asset at that scale | under 20 mm: 0.13 | under 10 mm: 0.1 | under 10 mm: 0.1, under 4 mm: 0.07 | under 10 mm: 0.1, under 4 mm: 0.07 (the registry body pen of 0.2 mm would close a 2 mm figure in the line views) |
| Key-lined cream parts | all | all above 30 mm | only the ones that define the figure (head, cabin, plinth) | head or roof only |

How to get from one rung to the next, in this order:

1. **Drop** what is below the smallest feature and tells nothing: buttons, pupils, mouth, nostril, door handle, hub star, wiper, seams, crests.
2. **Merge** rigid neighbours of one colour into one shape of the larger part: sock into shank (1:200: mustard sock stays as the accent, see 3),
   collar into head or torso, bumpers into one bar, sleeve and band into the mast, quiff into hair, muzzle into head.
3. **Keep one signature accent** per asset in mustard or burnt orange down to 1:200 (tie, tail tip, hubcap, finial, apples, chair buttons become
   nothing but the kidney stays mustard). At 1:500 the accent survives only if it is at least 100 mm real, otherwise its colour goes to the mass.
4. **Thicken** every carrier below the minimum to the minimum, keeping its taper ratio and its axis (chair legs, lamp mast, cat legs, twigs);
   thicken towards the inside of the envelope, never outwards.
5. **Count down** repeated things by halves and enlarge the rest: 16 apples → 8 → 5 → 0; 7 leaves → 3 → 0 → 0; 4 cat stripes → 3 → 2 → 0;
   7 crown discs → 7 → 5 → 3 (disc radii grow so the outline keeps the envelope).
6. **Flatten the print**: swap treated swatches for their `-flat` twin where the table says so (a 0.4 mm screen on a 2.5 mm torso prints as freckles); a part has one variant in all three views and in 3D, all segments of one limb the same.

## 3. Per kind

| Kind | 1:100 | 1:200 | 1:500 |
|---|---|---|---|
| Human | wedge torso, hips, belt; every limb taper; mitten hands; sock; pointed shoe (foot + toe); pebble head, hair with quiff merged, one eye dot per visible eye, nose wedge merged into the head outline; tie and collar (front). No mouth | torso wedge, hips (belt gone), thigh, shank (sock gone), sleeve, forearm, a small cream mitten on `hand` where the realistic 1:200 draws the hand, shoe as one wedge on `foot` with the toe merged (unless a pose or clip of the asset bends the toe), head with the nose in its outline + hair cap (neck and collar gone under the head), tie as a mustard sliver 70 mm wide in front view and plan: the one accent | torso wedge and hips, thigh, shank, sleeve, forearm with the hand as its rounded end, shoe wedge, cream head with brown-black hair cap; all flat; limbs at least 80 mm thick; no tie, no sock |
| Tree, shrub | all crown discs, cores with `shade`; trunk, leader, scaffold tapers (spurs gone); half the fruit, larger; 3 leaves | 5 discs (cores merged into their neighbours), trunk flare + trunk + leader as one or two tapers, 4 scaffolds only where they show below the crown; 5 fruit dots of 0.16 m; no leaves | lollipop: 3 discs (low, shoulder, top) on the bone the realistic 1:500 crown rides on, one taper trunk with a flare; no limbs, no fruit |
| Animal | trunk lofts, all limb tapers, paws, tail tapers with tip, wedge head, ears, one almond eye per side, cream bib and muzzle, 3 stripes; no pupils, nose, chin, whiskers, inner ears | trunk as two lofts, limbs as the realistic 1:200 groups them (thigh, lower, foot), tail tapers with the dark tip, wedge head with ears, 2 stripes; paws lose their own shape (cream tip only if at least 50 mm); all flat | only if the asset draws 1:500: one trunk, one taper per moving limb bone, head wedge, tail; one ink + structure |
| Furniture | tapered legs, stretchers, pad (no welt), kidney/boomerang back, posts; no buttons | legs at least 36 mm, pad, back, posts; stretchers only if the realistic 1:200 keeps them | pad + back + four leg tapers at least 80 mm (front view: two) under the pad; posts merged into one wedge; nothing else |
| Vehicle | hull with arches and fins, cabin, 2 side windows, door line (the one open stroke), flash, lamps, one-piece bumpers, tyre + whitewall + hubcap (no star), bonnet and tailgate plates on their hinges | hull with fins, cabin with one glass band per view, flash, tail and head lamps as mustard dots, bumpers, tyre + hubcap (whitewall gone), bonnet and tailgate plates | hull with fins, cream cabin with a teal glass band, tyres as brown-black discs with a mustard centre if it is at least 100 mm; bonnet and tailgate plates only if the realistic 1:500 keeps their bones drawn |
| Object, lamp, sign | plinth, mast with sleeve and mustard band, finial, boomerang with eye, saucer + lens; `shade` strip gone unless 3 mm wide | plinth, mast (at least 36 mm at the top) with sleeve and band merged into one dark collar, finial, boomerang without eye, saucer with a cream lens | needle mast at least 80 mm, boomerang, saucer; plinth only if at least 100 mm high |

## 4. 3D per scale

- The body has the masses of the 2D drawing of the same scale, one solid per drawn part (wheels: tyre + cap; a mirrored part once per side).
  Print effects have no solid. Parts that the drawing merges are one solid; never keep a 1:50 solid that the drawing of this scale has dropped.
- Solid kinds stay retro: turned tapers (`revolve`) for limbs, legs, masts and trunks; `ellipsoid` discs and beads; boxy `loft` wedges (exponent 3.5–5)
  for torsos and hulls; plan-shaped `extrude` plates for pads, kidneys, boomerangs, fins. A capsule only with two different radii (a tapered rod), never as a sausage.
- The thickening of rule 4 is the same number in 2D and 3D, so the silhouettes agree (target ≤ 3 %, limit 5 %).
- Ground contacts on y = 0: thickened legs and feet are lengthened or shifted so they still touch the ground, not sunk through it.
- Bones: only bones the realistic representation of that scale still draws; a part whose bone the realistic scale has given up rides on the parent
  that the realistic scale uses (tree crown on `ld` at 1:500), so styled and realistic move alike.

## 5. Decisions texts

Every scale states its own `decisions` (`essence`, `proportions`, `simplified`, `omitted`, each en + de) and names what was merged and dropped
against the next finer scale, and every thickening with its real size ("legs drawn 80 mm thick so they print").

## 6. Tools of the retro workers (`T2/🧰️retro/`)

| File | Purpose |
|---|---|
| `board.py` | the drawing board and workbench as a module: `Atelier(asset, folder, scale)` for 2D and `Bench(asset, folder, scale)` for 3D with the helpers of the approval work (`bez`, `blob`, `arc`, `taper`, `fair`, `turned`, `slab`, `loft`, `plate`, `lathe`, `along`, `upright`, …). `write()` sets only `representations[scale]` and `volumes[scale]` of the rendition file and leaves every other scale byte-identical in content; a new asset gets a new file |
| `<slug>.py` | one script per asset with every number set by hand, one function per scale |
| `rest.ts` | rest frames of any asset: `<bun> rest.ts <category/slug> …` → `T2/🗑️generated/retro/rest/<slug>.json` (read by `board.py`) |
| `proof.ts` | `<bun> proof.ts --asset <slug> --scale <50|100|200|500> [--pose id | --clip id --t s]`: schema-free semantic validation (`validateRendition`, kernel validators, envelope), 2D proof through the real pipeline (elevation, front, plan; solid and line), axonometric views of the styled body, silhouette deviation 3D against 2D, one contact PNG in `T2/🗑️generated/retro/<slug>-<scale>[-pose].png` |

Use `T2/🧾️tools-ready.md` of the engine agent as well once it exists; these tools only make sure nobody waits.
