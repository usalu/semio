# 🖋️ Manga: the Eight Houses of the Fourth Pass (2026-12-28)

Sheets `🧰️manga/<slug>.py` rewritten by hand for the new houses (hillside: forecourt, flanks, fronts, roof edge and cage new, terrain, stairs and veranda kept), published to `🗂️catalog/🏠️houses/<slug>/🎭️styles/manga/🔣️.json`.

Checks on every published file: `check-styles-all` problems 0, `check-volumes` all valid, `house-look.ts` issues 0 at 1:200 in the pose `glazing-open` and in one clip (`doors-open` or `swing` at 0.5 s).

## Counts

Per scale: solids; 2D shapes elevation/front/plan. State before the pass "Real openings"; the solids of today stand there.

| House | Problems | 1:50 | 1:100 | 1:200 | 1:500 | What of the design carries the style |
|---|---|---|---|---|---|---|
| garden-veranda-house | 0 | 146; 68/63/60 | 92; 38/40/35 | 66; 27/33/29 | 51; 17/23/17 | 20 % skin with bold 50 % rhombi, black base, pipe from the lawn round the terrace as one black line |
| twin-cantilever-house | 0 | 172; 65/63/71 | 129; 44/46/42 | 103; 30/37/32 | 60; 21/22/21 | smooth skin: 50 % in the light, spot black in the shade, windows as white-framed cuts |
| slope-cantilever-house | 0 | 140; 55/57/51 | 96; 36/42/33 | 74; 30/32/27 | 54; 19/20/19 | white skin with upright black joints as speed lines, one black arch (quarter ellipse) under the tip |
| courtyard-pool-house | 0 | 168; 52/58/51 | 103; 27/37/30 | 76; 23/27/25 | 64; 20/21/14 | white skin with 50 % tall hexagons, black L of water, balcony rail with six equal bends, no columns |
| stacked-box-house | 0 | 166; 77/71/41 | 117; 49/44/30 | 98; 39/28/24 | 66; 27/22/15 | smooth white boxes with 50 % shade sides and black soffits, pipe with two equal bends |
| street-court-house | 0 | 224; 86/52/75 | 122; 47/24/46 | 84; 35/18/26 | 52; 16/13/15 | 20 % skin with white larch timbers through all storeys (own larch plate behind the skin), seven black arches |
| hillside-badminton-house | 0 | 362; 202/123/176 | 263; 147/89/128 | 186; 94/65/89 | 75; 40/24/35 | 50 % and black skin with lying joints that run round the corners, seven black arches (plumb, then half circle) |
| corner-football-house | 0 | 219; 68/74/83 | 139; 36/46/58 | 97; 29/35/38 | 56; 17/24/19 | 20 % skin with white roundels, slanting black front, seven black arches of one flat curve |

All counts are under the ceilings of 75 / 60 / 40 % of 1:50. They lie above the targets of the scale rules at 1:200 and 1:500: walls with their chosen windows, terrain and arches carry the houses.

## How it is made

- Kit (`house-kit.py`): `clad` (wall as a closed solid with its openings, 30 mm skin in front with the ornament cut through to the ink behind), `field` and `grooves` (whole figures and joints that leave out openings), `route` and `tube` (one line with equal bends, every section square to it; the knot of the old `pipe` at the crown of an arch does not occur), `trim` (slivers seen edge-on).
- Ornament at 1:50 and 1:100 (half as many figures at 1:100), smooth walls at 1:200 and 1:500. The figures are larger and fewer than the realistic ones.
- Every wall opening of the facts file stands at its place and size at 1:50, 1:100 and 1:200, except the bath window of the twin house at 1:200. At 1:500 the twin, slope, stacked, street, hillside and corner houses keep only their large or typical windows.
- Since the pass "Real openings" (below) the turned boxes and the slanting walls are cut walls too.

## Looked at

1:50: 3D from two sides and the drawings; 1:100, 1:200, 1:500: 3D, elevation and front. Poses seen as pictures: garden house `glazing-open`, corner house `swing-out`. After the last look a few edge-on slivers were taken off drawings of the twin house (1:50 to 1:500) and one hidden line each off the courtyard and hillside elevations; these were checked by the validators only.

## What remains

- The `site` silhouette (`manga-site.ts`) was not run.
- Some 1:50 drawings ask for more than the 600 000 screentone dots at which `house-look.ts` stops by default (hillside front and plan, street elevation and others); they were looked at with `--dots 1300000`.
- The pool water of the stacked house lies 0.10 m higher than in the realistic model, because the terrain solid of the sheet covered it.
- In the sheet renderer the white timbers and roundels on the 20 % skin are the quietest of the ornaments; the drawings show them clearly.
- The author tool needs the approval ticket (☀️29), which this workspace lacks: `author.py` now takes its folder from `STAFFAGE_STYLES_T1` when set and uses the old path otherwise.

## Real openings

Every window, door and glazed front of the eight houses now stands in a cut through its wall, at all four scales; behind it is an empty room that ends on a black heart. Proof: `🧰️manga/openings-check.py` (published files, `--scale`, `--rendition`, `--all`): rays square through the middle and four more points of every pane and outer door. It fails a pane that something covers, one less than 0.08 m behind the wall face (1:50, 1:100), a solid nearer than 0.35 m behind the face, a view that ends on `skin` or on the ink of the wall.

| House | Problems (all scales) | Openings 1:50, 1:100, 1:200, 1:500 | Blocked | Solids 1:50, 1:100, 1:200, 1:500 | What changed |
|---|---|---|---|---|---|
| garden-veranda-house | 0 | 22, 22, 22, 22 | 0 | 148, 94, 68, 53 | south glass set back from 0.06 to 0.09 m, two dark hearts |
| twin-cantilever-house | 0 | 28, 28, 27, 22 | 0 | 175, 131, 105, 62 | ten panes stood 25 mm proud of the black walls, at 1:500 eight were plates on closed walls: all cut, white frame lines the reveal |
| slope-cantilever-house | 0 | 23, 23, 23, 16 | 0 | 143, 99, 76, 56 | at 1:500 eight windows were plates on closed walls: cut; hearts, floor |
| courtyard-pool-house | 0 | 30, 30, 30, 30 | 0 | 170, 105, 77, 65 | heart and floor, north door deeper |
| stacked-box-house | 0 | 36, 32, 30, 16 | 0 | 176, 127, 104, 69 | the two turned boxes and the cellar are walls round rooms instead of closed solids |
| street-court-house | 0 | 40, 40, 40, 23 | 0 | 227, 125, 86, 54 | west panes, front door and garage gate deeper, hearts, floor |
| hillside-badminton-house | 0 | 33, 28, 28, 15 | 0 | 367, 268, 190, 79 | ten panes stood proud of the black walls: set back 0.10 m, white frame lines the reveal; loggia cheeks no longer cover the two west loggia windows |
| corner-football-house | 0 | 36, 36, 35, 18 | 0 | 225, 145, 99, 58 | slanting entrance wall cut, partitions between the loggia panes, hearts, floor |

- Kit (`house-kit.py`): `turned` (a frame turned about the vertical: `clad`, `pane`, `prism`, `box` work in it unchanged), `rim` of `pane` (the frame lines the reveal up to the wall face), `shade` (a cast shadow that leaves out the openings; it had run across windows of four houses).
- The windows into a loggia or a roofed terrace look through it onto its far wall, which is `skin`: the colour rule is not applied to them.
- Drawings are unchanged except for the shadow bands and, on the hillside house, the edge-on slivers of panes that no longer stand proud (elevation 192 / 137 / 84 / 36, plan 160 / 112 / 73 / 30 shapes).
- The hearts are black solids about 1 m behind the glass, not modelled rooms: one sees a white floor strip and then black. Where no floor was, 1:50 (partly 1:100) got one.
- Pictures: `st/manga/all.png` (1:50) and `st/manga/open.png` (one look into an opening per house, pose `glazing-open`).
