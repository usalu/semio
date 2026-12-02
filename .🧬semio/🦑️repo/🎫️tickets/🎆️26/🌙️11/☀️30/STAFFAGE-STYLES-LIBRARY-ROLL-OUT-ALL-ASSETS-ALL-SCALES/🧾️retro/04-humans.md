# 🧾️ Retro, chunk 04-humans (worker retro-b)

Five humans, each at 1:50, 1:100, 1:200 and 1:500, 2D (`representations`) and 3D (`volumes`), new files
`S/🗂️catalog/👤️humans/<slug>/🎭️styles/retro/🔣️.json` (`S` = `🎓️teaching/🏛️architecture/🧍️staffage`).
Method, board and tools as in `🧾️retro/01-humans.md` (one hand-set script per asset `T2/🧰️retro/<slug>.py`, one function per scale; every part
stands once as shape and solid, so drawing and body are one figure in every pose). New here: parts on leaning or lateral bones are set in the
frame of their own bone (`own` lofts: scooter driver's trunk and cap, painter's chest, easel legs, mast, brace, tray, canvas, palette, the toddler),
and `path` lofts stand across a hand-set path (kidney backrest, tiller).

## Result

Shapes = elevation / front / plan (identical in the three views because every part is a placed body). Envelope 2D = largest edge deviation per view
against the realistic drawing of the same scale in the default pose; 3D = per axis against the realistic body at rest (lateral / up / ahead).
Tolerance 10 %. Silhouette = 3D body against the 2D drawing in the default pose, largest of the three views.

| Asset | Scale | Shapes | Solids | Envelope 2D % | Envelope 3D % | Silhouette % |
|---|---|---|---|---|---|---|
| mobility-scooter-user | 1:50 | 60 / 60 / 60 | 60 | 3.0 / 3.0 / 0.4 | 0.0 / 3.0 / 0.0 | 0.0 |
| | 1:100 | 46 / 46 / 46 | 46 | 3.0 / 3.0 / 0.4 | 0.0 / 3.0 / 0.0 | 0.0 |
| | 1:200 | 28 / 28 / 28 | 28 | 1.4 / 1.4 / 0.4 | 0.6 / 1.4 / 0.4 | 0.6 |
| | 1:500 | 24 / 24 / 24 | 24 | 0.5 / 0.4 / 0.5 | 0.0 / 0.4 / 0.5 | 0.0 |
| nurse-walking | 1:50 | 35 / 35 / 35 | 35 | 1.3 / 1.0 / 1.2 | 1.4 / 0.0 / 3.0 | 0.4 |
| | 1:100 | 27 / 27 / 27 | 27 | 1.3 / 1.0 / 1.3 | 1.0 / 0.1 / 2.9 | 0.0 |
| | 1:200 | 16 / 16 / 16 | 16 | 2.4 / 2.2 / 2.6 | 1.0 / 0.1 / 2.6 | 0.0 |
| | 1:500 | 14 / 14 / 14 | 14 | 2.0 / 1.9 / 2.0 | 1.9 / 0.1 / 0.8 | 0.0 |
| office-worker-carrying-laptop | 1:50 | 39 / 39 / 39 | 39 | 3.2 / 2.5 / 3.2 | 2.8 / 0.0 / 2.9 | 0.4 |
| | 1:100 | 27 / 27 / 27 | 27 | 3.3 / 2.5 / 3.3 | 2.5 / 0.1 / 2.7 | 0.0 |
| | 1:200 | 18 / 18 / 18 | 18 | 4.8 / 2.5 / 4.8 | 2.5 / 0.1 / 2.7 | 0.0 |
| | 1:500 | 15 / 15 / 15 | 15 | 5.0 / 2.6 / 5.0 | 2.5 / 0.1 / 2.7 | 0.0 |
| painter-at-easel | 1:50 | 47 / 47 / 47 | 47 | 0.3 / 1.1 / 1.1 | 0.8 / 0.0 / 0.3 | 0.0 |
| | 1:100 | 34 / 34 / 34 | 34 | 0.3 / 0.7 / 0.7 | 0.8 / 0.0 / 0.3 | 0.2 |
| | 1:200 | 25 / 25 / 25 | 25 | 0.4 / 0.2 / 0.4 | 0.0 / 0.0 / 0.4 | 0.0 |
| | 1:500 | 19 / 19 / 19 | 19 | 1.7 / 2.5 / 2.5 | 3.1 / 1.7 / 0.7 | 0.0 |
| parent-carrying-toddler | 1:50 | 54 / 54 / 54 | 54 | 2.1 / 0.9 / 2.0 | 0.4 / 0.0 / 0.9 | 0.3 |
| | 1:100 | 40 / 40 / 40 | 40 | 2.3 / 0.9 / 2.3 | 0.4 / 0.0 / 0.2 | 0.2 |
| | 1:200 | 31 / 31 / 31 | 31 | 1.8 / 0.9 / 1.8 | 0.4 / 0.1 / 0.1 | 0.2 |
| | 1:500 | 28 / 28 / 28 | 28 | 1.8 / 1.6 / 1.8 | 1.7 / 0.1 / 1.0 | 0.2 |

Validation (all five, all four scales): ajv against `S/🧬️schema/🎭️style/🔣️.json` ok; `validateRendition` against the registry on disk 0 issues;
`T2/🧰️check-volumes.ts --style retro` "all valid (5 files)"; `T2/🧰️check-styles-all.ts --style retro` reports only `manifest-styles-mismatch`
rows (the manifest does not list the new renditions yet; coordinator).

Poses and clips checked besides the default pose at every scale (validators and silhouette ≤ 0.6 %; the sheets marked "seen" were opened):

| Asset | Pose | Clip instant |
|---|---|---|
| mobility-scooter-user | `greeting` (1:50, seen) | `reach-into-basket` 3 s (1:200) |
| nurse-walking | `standing` (1:50) | `brisk-walk` 0.3 s (1:100) |
| office-worker-carrying-laptop | `contact-left` (1:50, seen) | `walk-cycle` 0.5 s (1:100) |
| painter-at-easel | `stepping-back-to-look` (1:50) | `painting-strokes` 1 s (1:100) |
| parent-carrying-toddler | `hoisting` (1:50) | first clip 0.4 s (1:100) |

## Per asset

- **mobility-scooter-user** — seated driver: burnt-orange wedge jacket in the frame of the leaning `torso`, brown-black legs with mustard socks,
  cream mittens, moustache, mustard bobble cap with dark cuff and burnt-orange bobble. Scooter on `chassis`: two teal hull pods with burnt-orange
  tail fins, brown-black deck, cream bumper, mustard headlight, teal seat cushion and kidney backrest (loft along its lean), armrests on posts,
  needle tiller, console, handlebar with mustard grips, mustard basket with the `rule` hatch (1:50 only), four tyre discs on the wheel bones with
  mustard hubcaps and a star that shows the roll. 1:500: 24 parts, deck merged into the front pod.
- **nurse-walking** — teal wedge tunic (chest on `torso`, waist on `lumbar`, hips on `pelvis`) with a cream V-neck, mustard fob watch and patch
  pockets, one turned hem bell per thigh so the hem swings with the stride, brown-black trousers, mustard compression socks, cream clogs, bare
  cream forearms and mittens, rouge and lips, burnt-orange bob (cap + fringe). 1:200: sock band is the accent; forearm ends as the hand.
- **office-worker-carrying-laptop** — teal wedge overcoat with three buttons, pocket flaps and a long turned bell per thigh, mustard scarf ring and
  tail, brown-black trousers and pointed shoes, cream cuffs, mittens and ears, brown-black hair with quiff, burnt-orange laptop slab on `laptop`
  (inner side of the right forearm). 1:500: laptop drawn 80 mm thick, it is the accent that survives.
- **painter-at-easel** — stooped burnt-orange wedge jacket on the leaning `chest` with a flared skirt on `torso` and a mustard waistcoat strip,
  teal trousers, round cream spectacles behind the eyes, white nape hair, teal flat cap with dark peak; mustard palette on `palette` with three
  dabs, brush on `brush` with a burnt-orange tip; easel: three tapered legs, mast, stay, brace and tray each on its bone, cream canvas with a teal
  field and a mustard sun on `canvas`. 1:500: three legs, canvas, palette; brush dropped (36 mm).
- **parent-carrying-toddler** — teal wedge coat (chest, waist, hips) with a bell per thigh, mustard scarf and end, brown-black jeans and boots,
  dark mittens, burnt-orange beanie with dark cuff; toddler on its 14 bones: burnt-orange turned bean, four limbs of two stubby tapers each,
  mustard mittens and hat with a teal bobble, round cream head with eyes and rouge on the side it faces, dark boots. The left forearm is painted
  over the toddler in the front view, the right one under it.

## Deviations from `🎚️retro-scale-rules.md` (deliberate) and open issues

- **Counts above the ladder.** 1:100 is 69 to 77 %, 1:200 is 46 to 57 % and 1:500 is 38 to 52 % of the 1:50 shapes. The floor "one shape per bone
  that still moves" decides: 18 to 30 moving bones (the toddler alone has 14, the easel 7, the scooter 3) against 35 to 60 shapes at 1:50.
- **Ink count at 1:500.** Scooter (basket), painter (palette) keep one mustard accent of at least 100 mm besides three inks (rule 3 of the ladder).
- **Key lines at 1:200 and 1:500 beyond the head**: the nurse's bare forearms and (1:200) clogs, the painter's canvas, the toddler's head. Unlined
  cream on cream paper would remove what the figure is about.
- The office worker's 2D elevation deviates up to 5.0 % at 1:200 and 1:500: the realistic drawing carries the hand further ahead of the laptop
  than the merged forearm and mitten reach.
- The scooter's cap bobble stands 45 mm above the realistic cap (3.0 % of the height).
- Front views of faces at 1:50 read a little mask-like where eyes, nose wedge and mouth bar sit close (scooter driver, office worker); 1:100 and
  smaller are unaffected.
- No `weights`; clips opened or checked at one instant each; the realistic hem of the coats is skinned over pelvis and thighs, mine is one bell per
  thigh plus a hip block, so a wide stride opens a vent at the front (visible in `contact-left`).

## Registry

Nothing needed. The manifest rows of the five assets need `retro` in `styles` (coordinator, `T1/🧰️manifest-styles.py`).
