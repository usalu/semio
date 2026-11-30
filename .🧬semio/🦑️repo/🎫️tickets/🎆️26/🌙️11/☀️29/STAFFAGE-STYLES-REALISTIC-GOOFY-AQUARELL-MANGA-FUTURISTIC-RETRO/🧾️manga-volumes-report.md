# 🧾️ Manga volumes report

S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket folder. Style `manga`, scale 1:50.

## Deliverables

- `rendition.volumes["50"]` (status `authored`, `body`, `decisions` en/de) in all six manga renditions `S/🗂️catalog/<category>/<slug>/🎭️styles/manga/🔣️.json`:
  `👤️humans/standing-adult`, `🌳️vegetation/apple-tree`, `🐕️animals/domestic-cat`, `🛋️furniture/cafe-chair`, `🚜️vehicles/city-car`, `🪑️objects/street-lamp`.
- Ticket tools (inputs, kept):
  - `🧰️manga-volumes-<slug>.py` (six sheets): every solid typed by hand as literal numbers in grounded rest-pose metres (x ahead, y up, z left).
  - `🧰️manga-volumes-author.py`: serialiser. It only changes the frame (gives each solid the `transform` into the rest frame of its bone, frames from the real rig solver through
    `🧰️manga-eval.ts`), rounds and writes `rendition.volumes` into the rendition file, keeping the rest of the file. `--draft <dir>` writes copies instead of the catalog.
  - `🧰️manga-volumes-preview.sh <slug> [--pose | --clip --t] [--px-per-mm]`: builds a draft and runs the shared `🧰️styled-model-preview.ts` on it.
  - `🧰️manga-volumes-poses.sh [human|cat|rest|all]`: pose and clip checks, contact sheets to `🗑️generated/manga-volumes-poses`.
  - `🧰️manga-author.py` (the 2D author tool) now keeps an existing `rendition.volumes` when it rewrites a rendition.

Rebuild: `python3 🧰️manga-volumes-author.py && <bun> 🧰️manga-validate.ts`.

## How manga reads in 3D

- **Baked shadow planes.** The manga `look` is `unlit` with an ink outline, so shading is geometry: every shadow plane of the 2D drawings is a solid of its own in `black` or `tone-light`
  standing 1–6 mm proud on the faces turned ahead (+x) and left (+z), the two sides the elevation and the front drawing shade. Limbs and torso use one trick: a boxier, smaller loft
  shifted to that corner, so exactly one crisp corner band stands out (`shade()` in the human sheet). The lamp mast carries a quarter sector, chair members a corner band.
- **Crisp planes.** Boxy lofts (superellipse exponent 3–16), prisms extruded from hand-typed outlines, eight-sided frusta; no soft blends.
- **Spikes.** Hair, fringe, cheek and forehead tufts, the nose and every fold are cones (capsules with one radius 0): the tapered G-pen stroke as a body.
- **Eyes.** Large black ellipsoids set into the face with a white glint ball and a heavy lash (human), black eyes with glint (cat).
- **Palette.** Only `black`, `tone-dark`, `tone-light`, `white`; `tone` is the luminance of the swatch as in the 2D author tool.

## Per asset

Envelope = worst axis of the 3D box against the realistic body at rest (tolerance 5 %). Silhouette = edge deviation of the 3D silhouette against the manga 2D drawing (elevation / front / plan), default pose.

| Asset | Solids | Envelope rest (x / y / z) | Silhouette vs 2D | What was built |
|---|---|---|---|---|
| standing-adult | 95 | 0.0 / 1.6 / 1.8 % | 0.1 / 0.1 / 0.0 % | Pointed face loft, nose cone, black eyes with glint, lash and brow, black hair ellipsoid with 18 cones and 6 fringe cones plus a white highlight ring; boxy white hoodie (hem, belly, chest, hood, pocket, drawstrings, black hem band and cuffs) with 20 % shadow bands; 50 % jeans with black shadow bands; black slab sneakers with white sole and toe cap; hands as palm, three-finger mitten, index and thumb slabs on their own bones; folds as cones. |
| apple-tree | 87 | 1.8 / 1.9 / 2.2 % | 1.9 / 2.1 / 3.6 % | Five lobe clusters (29 ellipsoids, white towards the light, 20 % away from it) on the foliage bones, a 50 % mass deep in the crown, a 20 % lower core, 11 black underside discs, 15 black apples with glint; eight-sided trunk with black shadow face and jagged shadow plates, root flare, leader, four scaffold limbs (white at the fork, black towards the crown). |
| domestic-cat | 66 | 0.5 / 0.1 / 0.7 % | 0.4 / 1.1 / 1.1 % | Trunk of four boxy lofts, jagged chest ruff, cone limbs and tail with black rings and tip, wedge head, pyramid ears with black inside, cheek and forehead tufts as cones, large black eyes with glint, whiskers, tabby marks as thin black slices on back, thighs and forehead, 20 % belly. |
| cafe-chair | 26 | 0.1 / 0.0 / 0.4 % | 0.0 / 0.2 / 0.2 % | Square white legs and posts (prisms of the drawn side outline) with a black corner band each, black apron and side stretchers, bevelled 20 % seat with grain plates and a 50 % corner shade, two three-facet 20 % slats with black lower band and grain. |
| city-car | 60 | 0.1 / 0.0 / 0.0 % | 0.1 / 0.2 / 0.7 % | Three boxy lofts (20 % lower body, white upper body, glasshouse frustum with the drawn rakes and tumblehome), black crease, sill, arches, grille, intake, seams, handles, mirrors, corner lamps; black glass plates with white diagonal glints on windscreen, sides and hatch; bonnet and hatch on their bones; wheels with white rim, black hub and five swept blades (`repeat`) on the wheel bones. |
| street-lamp | 19 | 0.0 / 0.0 / 0.2 % | 0.7 / 0.2 / 0.2 % | White tapered mast with a black quarter-sector shadow plane, eight-sided black flare, collar, cap, square arm, blade brace, door with lock, luminaire of a white shell over a black underside with white lens and four black fins, white slab with two black faces. |

## Checks

- Kernel volume validators (`volumeIssues` through the preview tool): ok for all six, at rest, in every checked pose and clip. `style validators (volumes)`: ok.
- `🧰️manga-validate.ts` (style schema with ajv, `validateStyle`, `validateRendition`) on the written catalog files: schema ok, no issues, for the style and all six renditions.
- Rig (nothing detaches, nothing explodes; envelope against the realistic body in the pose, worst axis):
  human `pointing` 1.6 %, `arms-crossed` 4.2 %, clip `fanning` @0.4 s 3.0 %; cat `sitting-tail-wrapped` 2.1 %, `play-bow` 0.7 %, clip `walk-cycle` @0.3 s 0.7 %;
  tree `gale-windfall` 2.2 %, clip `gust` @0.5 s 2.2 %; car `bonnet-open` 0.7 %, clip `drive-by` @1 s 0.1 %; lamp clip `pole-sway-in-gust` @0.5 s 0.2 %; chair clip `tip-back` @0.5 s 0.4 %.
  Car `hatch-open` is 5.3 % in x in that pose only: the manga hatch is the drawn 0.70 m panel, the realistic hatch reaches further back when open; rest is 0.1 %.
- Looked at every contact sheet and at the enlarged axonometric views; iterated on the lamp shadow side, car lamps and bonnet, human shadow bands and drawstrings, cat eyes.

## Preview paths (regenerable, under `T/🗑️generated`)

- Default pose: `🗑️generated/styled-3d/manga/<slug>-contact.png`, `-axo-front-left.png`, `-axo-front-right.png`, `-axo-back-left.png`, `-axo-top.png`, `-silhouette-{elevation,front,plan}.png`.
- Poses and clips: `🗑️generated/manga-volumes-poses/<slug>-<name>.png`.
- Regenerate: `sh 🧰️manga-volumes-preview.sh <slug>`, `sh 🧰️manga-volumes-poses.sh`.

## Open issues

1. **Shared preview tool and manga pens.** `🧰️styled-model-preview.ts` puts the style pens on the cloned realistic drawing; the manga pens (texture 0.04 mm, detail 0.09 mm) are below the
   `office-laser` profile, so its axonometric `depict` throws `RepresentationError … no suitable representation at 1:50` for manga. `🧰️manga-volumes-preview.sh` runs a copy without that
   one line; the shared tool itself is not mine and is unchanged. Headless Chrome also failed now and then under load; the wrapper retries.
2. **Solid counts** of the human (95) and the tree (87) are above the typical 20–60 of the brief: the hair needs its cones and the crown its lobes to read as the drawing; both are below
   or near the realistic counts (95 and 219).
3. **2D inconsistencies found, 3D follows elevation and front.** The 2D plan of the chair bows the slats forward at the centre; the 3D slats bow backward like the real chair. The 2D plan
   of the tree places the lower masses differently from the 2D front (hence 3.6 % in plan). The 2D drawings were not changed.
4. **Depth cues of single views are not coat or cloth colours.** The far legs of the cat (50 % in the side drawing) and the far sleeve of the human (20 %) are white in 3D; the hair
   highlight is a ring instead of the zigzag; the slab hatching of the lamp and the cast shadow of the car have no 3D counterpart.
5. The preview draws realistic pen widths and banded light; the final manga `look` (`unlit`, outline 0.25 mm) will show the swatches flat, which is what the baked shadow planes are made for.
   Small parts (cat paws, eyes) look heavier in the preview than they will with the style outline.
