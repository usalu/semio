# 🛸 Futuristic: Eight Houses of the Fourth Pass (2026-12-28)

`🧰️check-styles-all.ts --style futuristic`, all eight houses together: renditions 8, scales 32, problems 0. Engine validators (`🔭️look-2d.ts`: volume and rendition) ok at every scale. Envelope within 4.2 % everywhere (limit 6 %).

State before the section "Real openings"; the solids of today stand there.

| House | Problems | Solids 1:50 / 100 / 200 / 500 | % of 1:50 (ceiling 75 / 60 / 40) | Skin and relief | Pipe | Pose or clip checked |
|---|---|---|---|---|---|---|
| garden-veranda | 0 | 173 / 118 / 65 / 45 | 68 / 38 / 26 | navy, teal rhombi | magenta, 3 bends of 1.6 m | glazing-open |
| twin-cantilever | 0 | 152 / 110 / 78 / 59 | 72 / 51 / 39 | smooth petrol, dark lawn | magenta, 4 bends of 0.73 m | swing-out |
| slope-cantilever | 0 | 243 / 175 / 75 / 45 | 72 / 31 / 19 | lit blue, dark upright ribs | magenta quarter ellipse | swing-out, doors-open |
| courtyard-pool | 0 | 277 / 156 / 76 / 63 | 56 / 27 / 23 | lit blue, holo hexagons | magenta, 6 bends of 0.8 m, open at the gate | glazing-open |
| stacked-box | 0 | 153 / 114 / 91 / 61 | 75 / 59 / 40 | smooth holo teal | magenta, 2 bends of 1.2 m | glazing-open |
| street-court | 0 | 371 / 235 / 97 / 57 | 63 / 26 / 15 | holo teal, dark upright timbers | 7 cyan arches | glazing-open |
| hillside-badminton | 0 | 449 / 300 / 181 / 94 | 67 / 40 / 21 | void navy, lying ribs | 7 cyan arches | glazing-open |
| corner-football | 0 | 335 / 201 / 109 / 73 | 60 / 33 / 22 | navy, lit roundels | 7 cyan arches | swing-out, glazing-open |

2D shapes per view equal the solids, except in the plan of hillside (430 / 291 / 176 / 94) and corner (319 / 197 / 109 / 73), where most net lines are left out so the court stays readable.

## What carries the style

- The hull is one quiet skin per facade before a dark core; the ornament is the only relief, 30 to 60 mm proud, whole figures only, none cut by an opening. Rhombi, hexagons and roundels are drawn about 1.7 to 2 times the real size, ribs and timbers fewer and broader. The relief ends at 1:100; from 1:200 the tone of the skin carries the house.
- Every window stands at its place in its size. Small ones are cyan lights, large ones panes; they grow by 0.1 m at 1:200 and 0.2 m at 1:500 around the same centre.
- The pipe is one smooth loft per line, no longer a facet strip. Magenta where it is a rail or a prop, cyan where it is a court arch; the court houses then have their one magenta accent in hoop, net tape or goals.

## Kit (`🧰️futuristic/house_studio.py`)

New: `bend` (pipe with equal arcs), `beat` (irregular rhythm), `field` (whole figures between openings), `ribs` (upright or lying, cut at openings), `outline` per scale, `v=` for pipes; `skin` always drawn as body, so nothing shows through a wall. Provenance notes are rewritten at every run. New tool `🔭️look-2d.ts`: the three drawings of a scale on one sheet, with poses and clips.

## Correction: parapet corners

The parapet plates left an open slit at the outer corners of the roof at 1:50 and 1:100 in garden-veranda and courtyard-pool, and also at the lower terraces of twin-cantilever and the bar roof of slope-cantilever. Bevelled corner pieces (three, three and four) and full-length plates (slope) close them. Checked from 35:22, 125:22 and 215:22: all eight houses at 1:50, the four corrected ones at every scale (the coarse scales are solid blocks with a rim).

## Real openings

Every window, door and glazed front stands in a hole of its wall at all four scales; behind it is an empty room that ends on a lit heart (`glow`). `🧰️check-styles-all.ts`: 8 renditions, 32 scales, problems 0. `🧰️futuristic/openings-check.py`: blocked 0 in all 32 cases (before: twin 28 of 28 at 1:50).

| House | Problems | Openings 1:50 / 100 / 200 / 500 | Blocked | Solids 1:50 / 100 / 200 / 500 | % of 1:50 (ceiling 75 / 60 / 40) | What is special |
|---|---|---|---|---|---|---|
| garden-veranda | 0 | 22 / 22 / 21 / 15 | 0 | 180 / 124 / 79 / 59 | 69 / 44 / 33 | one L-shaped heart and a small one in the tip; north light of the tip moved 0.05 m (up to 0.3 m at 1:500) to leave room for the loggia glass |
| twin-cantilever | 0 | 28 / 28 / 26 / 17 | 0 | 160 / 116 / 90 / 66 | 72 / 56 / 41 | hearts in both bars; 1:500 upper bar with a dark heart |
| slope-cantilever | 0 | 25 / 25 / 24 / 15 | 0 | 252 / 184 / 86 / 56 | 73 / 34 / 22 | one heart through tower and wing, one in the bridge; the two sliding leaves now touch |
| courtyard-pool | 0 | 37 / 31 / 29 / 23 | 0 | 283 / 162 / 87 / 74 | 57 / 31 / 26 | U-shaped heart, own room behind the loggia glass; leaf in the court without frame opens on the room |
| stacked-box | 0 | 44 / 34 / 33 / 19 | 0 | 171 / 128 / 101 / 68 | 75 / 59 / 40 | walls of the two turned boxes are turned plates with holes; four hearts, the two upper ones dark at 1:200 and 1:500 |
| street-court | 0 | 44 / 44 / 42 / 24 | 0 | 380 / 244 / 110 / 70 | 64 / 29 / 18 | one heart over two storeys, one in the top bar |
| hillside-badminton | 0 | 33 / 28 / 25 / 12 | 0 | 465 / 316 / 193 / 107 | 68 / 42 / 23 | four hearts; loggia fronts keep their dark mullions as a plate with holes |
| corner-football | 0 | 43 / 39 / 39 / 23 | 0 | 347 / 213 / 122 / 86 | 61 / 35 / 25 | skewed west front and loggia front cut in their own direction; frames of kitchen and living glass now enclose their leaf |

- Kit: `house_openings.py`, called by `House.finish`. The house scripts keep their plates; per storey one line `heart…` was added. The pass finds panes and their frame plate, cuts the skin plate (or first splits the exposed face of a closed block off as a plate), hollows the block behind to the heart, turns the frame plate into a ring that lines the reveal and sets pane and leaf back: 0.09 m at 1:50 and 1:100, 0.06 m at 1:200 and 1:500. Turned and skewed walls carry a rotation.
- The heart lies 0.4 to 1.4 m behind the wall face (the brief asks for 0.35 m); most rooms have a dark floor. Where the 40 % ceiling was tight the heart is left out at 1:200 / 1:500 and the room ends on the dark core.
- `openings-check.py` is the manga check with its distances unchanged. Changed: names of panes, doors and frames, and the material instead of the role for glass (cyan panes have the role `detail`). Windows that look through an open loggia are exempt from the colour rule, as in manga: names with `loggia`, garden `win-s-seat`, slope `win-w-7` and `win-e-6`, courtyard `win-c-low`, `win-c-high`, `win-e`. Added exemption: the two hanging pods 0.7 m in front of the top loggia glass of hillside do not count as a cover.
- The check does not see a hole that is larger than its pane. That fault appeared once at 1:200 and 1:500 (street) and was found in the pictures; all houses were then looked at closed, 1:50 and 1:100 from 35 and 215, 1:200 and 1:500 from at least one side.
- Drawings: figures unchanged; panes inside a wall are no longer drawn edge-on; behind a leaf without frame plate a dark figure `room-…` appears when it opens.
- Texts: only "proud panes" became "panes set back" (en, de), and the part numbers in the notes count the new bodies.
- Pictures: `$X/st/futuristic/all.png` (1:50) and `$X/st/futuristic/open.png` (pose `glazing-open`).

What remains here: twin has 41 % at 1:500 (one or two solids over the ceiling of 40 %). Behind the glass is one plain lit surface, no furniture or room walls. At 1:200 and 1:500 the bevelled corners of garden and courtyard are lit flat instead of softly along the storey, because the wall is now several solids. Where the loggia core stood free (corner, gallery glass) a dark strip of core stays visible beside the pane, as before. `--eye` and `--measure` of the kit still show the plates before the cut.

## What remains

- Relief stands proud instead of pressed in: a recess is not possible with the plate kit without cutting every wall.
- The skewed west front of corner-football has six free discs only; its panes leave no more room.
- Two shapes that share a height in a view are ordered by a forced break of the paint order (garden, twin, slope, courtyard, corner); no wrong overlap was seen in the pictures.
- Counts above the targets of the scale rules are explained in `decisions`; all are below the ceilings.
- Free-throw circle, second handrail of the hillside court stair, most of the net mesh and all interiors are left out.
- The realistic silhouette figure of the old report was not measured again; envelope and validators were.
- Pictures: `$X/st/futuristic/` (`all.png`; per house `<slug>-fine.png` for 1:50 and `<slug>-coarse.png` for 1:100 to 1:500).
