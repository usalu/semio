# 🎨 Aquarell: the Eight Redesigned Houses

All eight sheets (`🧰️aquarell/<slug>.py`) are new; nothing of the old houses is left in them. `🧰️check-styles-all.ts --style aquarell --asset <slug>` prints `problems 0` for each house, `h-schema.ts` says valid, and at 1:200 the pose `glazing-open` and the clips `doors-open` and `swing` pass the volume and style validators.

## Counts

State before the pass "Real openings"; the solids of today stand there.

Solids and 2D shapes (elevation / front / plan). Ceilings against 1:50: 75, 60 and 40 %; every column is at or under them.

| House | Problems | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|---|
| garden-veranda-house | 0 | 64; 48 / 41 / 43 | 48; 36 / 30 / 30 | 37; 28 / 24 / 18 | 25; 19 / 16 / 11 |
| twin-cantilever-house | 0 | 81; 38 / 40 / 46 | 60; 28 / 30 / 34 | 47; 22 / 24 / 24 | 32; 15 / 16 / 18 |
| slope-cantilever-house | 0 | 64; 26 / 47 / 30 | 48; 19 / 35 / 22 | 38; 15 / 25 / 18 | 25; 10 / 18 / 12 |
| courtyard-pool-house | 0 | 82; 29 / 39 / 46 | 60; 21 / 29 / 27 | 49; 17 / 23 / 18 | 32; 11 / 15 / 14 |
| stacked-box-house | 0 | 74; 63 / 35 / 36 | 55; 47 / 26 / 27 | 44; 37 / 21 / 21 | 29; 25 / 14 / 14 |
| street-court-house | 0 | 86; 38 / 28 / 23 | 62; 28 / 21 / 17 | 51; 22 / 16 / 13 | 34; 15 / 11 / 9 |
| hillside-badminton-house | 0 | 74; 52 / 32 / 36 | 55; 39 / 24 / 25 | 44; 31 / 19 / 18 | 29; 20 / 12 / 14 |
| corner-football-house | 0 | 73; 29 / 29 / 18 | 54; 21 / 21 / 13 | 43; 17 / 17 / 10 | 28; 11 / 11 / 7 |

## What of the design carries the style

| House | Skin and facade | Pipe |
|---|---|---|
| garden-veranda-house | skin `sap-green-pale`, rhombi `sap-green` cut out of the skin plates (0.42 x 0.74 m, 0.56 x 0.94 m at 1:100), three small windows of the bridge walls in full ultramarine, veranda in two sienna tones | yellow ochre, three bends of 1.6 m |
| twin-cantilever-house | smooth `shadow-blue` bars, windows and guards as bare paper with one ultramarine reflection, ultramarine shade under both cantilevers | burnt sienna, four plan bends and two ends of 0.725 m |
| slope-cantilever-house | skin `yellow-ochre-pale`, upright grooves in `yellow-ochre` at irregular steps, seven small windows on the west wall, six on the east wall | alizarin, one arc |
| courtyard-pool-house | skin bare paper, tall hexagons in `yellow-ochre-pale` (0.42 x 0.76 m, 0.62 x 1.12 m at 1:100), decks stepping to the L of the pool | alizarin, six bends of 0.8 m, down on both sides of the gate |
| stacked-box-house | three smooth `yellow-ochre` boxes turned 0, 15 and 30 degrees, sienna shade under each flight | ultramarine (the palette has no violet), two bends of 1.2 m |
| street-court-house | skin `neutral-tint-pale`, larch timbers in `burnt-sienna` over all storeys, lifted before every window, crimson court | ultramarine, one arch set down seven times |
| hillside-badminton-house | skin `neutral-tint`, the joints between the lying ribs left open in the pale first wash, three stacked loggias | sap green, one arch set down seven times |
| corner-football-house | skin `burnt-sienna-pale`, roundels in `alizarin-pale` (0.62 m, 0.95 m at 1:100), slanted glass end, green pitch | ultramarine (the palette has no turquoise), one arch set down seven times; stair guard as a thin line at 1:50 |

## Kit (`h_kit.py`)

- `facade`: one plate of skin per wall with ornament and window openings cut out of it, in front of walls in the second pigment. One solid per wall, real recesses, no slice through a wall visible. The windows cut it by themselves (see "Real openings"). In the drawing all figures of a wall are one wash with many blots.
- `cube`, `push` (outline with openings), `turned` (turned boxes), `again` (equal parts set down several times), `window`, `lattice`, `upright`, `band`.
- `pipe`: the section is carried along the line without turning about it. The older lofts twisted between two bends and pinched the pipe on long straights.
- `bent`: straight lines with equal arcs from hand-set corners. `tell` writes the decisions in both languages.
- New tools: `h_survey.py` (realistic body as world boxes), `h_count.py` (counts against the ceilings), `h-look.ts` (2D sheet with elevation and front in one row).

## What remains

- Rhombi, hexagons, roundels, grooves and timbers end at 1:100, as in the realistic model; 1:200 and 1:500 are smooth.
- Ornaments are larger and fewer than the realistic ones, so rows differ from the realistic ones in number and height.
- Nets are a blue wash in the drawings and not modelled.
- The palette has no violet, turquoise or orange: the pipes of stacked-box, corner-football and twin-cantilever take the nearest pigment.
- In the slope house the swing is bound to `house` in the side elevation: its bone is edge-on there and cannot carry a drawn shape. Front and model move with the bone.
- The preview draws glass opaque; guards look like solid bands there.
- The old review sheets in `🗑️generated/review/aquarell/` were not renewed; pictures are in the scratch folder `st/aquarell/`.

## Real openings

Every window, door and glazed front of the eight houses stands in a cut through its wall at all four scales; the pane sits 0.10 to 0.15 m behind the wall face and behind it is an empty room that ends on a dark sepia heart. Before, all 227 panes and doors at 1:50 lay in front of a closed wall or core (the same check on the files from before: blocked in all eight houses).

Proof: `🧰️aquarell/openings-check.py` (copy of the manga check; distances and the rule on what one sees are unchanged). Adapted: repeated solids are unrolled, the windows of loggia walls are named (`THROUGH`), the garage and the gate count as doors, plates called `-frame` are not ignored (here they are walls), and the neighbour leaf of a sliding pair is looked for at the track distance of the thicker panes of 1:200 and 1:500.

| House | Problems (all scales) | Openings 1:50, 1:100, 1:200, 1:500 | Blocked | Solids 1:50, 1:100, 1:200, 1:500 | What changed |
|---|---|---|---|---|---|
| garden-veranda-house | 0 | 22, 19, 17, 10 | 0 | 73, 53, 42, 29 | L and bar are walls round one room, the tip is a frame with the room behind the glass front |
| twin-cantilever-house | 0 | 28, 27, 23, 13 | 0 | 93, 68, 55, 37 | ground floor one T-shaped shell, long bar walls between two slabs; parapets no longer cross the terrace doors |
| slope-cantilever-house | 0 | 23, 20, 18, 9 | 0 | 74, 54, 43, 29 | both masses are shells; hill and lawn ran through the rooms and are cut out under the house |
| courtyard-pool-house | 0 | 30, 30, 30, 17 | 0 | 91, 66, 54, 36 | the U is one shell up to the tip of the arm; glass of the hall split so that its slider opens something |
| stacked-box-house | 0 | 34, 28, 20, 9 | 0 | 95, 70, 57, 38 | four shells, two of them turned; hobby room and loggia with fixed and sliding leaves |
| street-court-house | 0 | 40, 40, 40, 25 | 0 | 94, 68, 56, 37 | long walls as one plate over all storeys; the sliding door has its fixed light |
| hillside-badminton-house | 0 | 26, 24, 22, 9 | 0 | 77, 57, 46, 30 | long walls as one stepped plate, slabs, three loggias with rooms behind the glass |
| corner-football-house | 0 | 33, 33, 29, 16 | 0 | 87, 65, 52, 34 | ground floor a shell with its slanted wall cut, tube of walls and slabs |

### Kit (`h_kit.py`)

- `window` sets its pane back into the reveal and registers its opening. The walls are built last (`raise_walls`): each window cuts the skin plate and the wall it stands in, enlarged windows cut the enlarged hole, a window left out at a scale leaves its wall closed. Pane and hole cannot disagree. `back=1` puts a leaf on the rear track.
- `shell`: walls of a mass along its plan outline. An edge with a window is a wall of its own with the hole, the blind edges between are one wall round the corners; slanted corners are mitred. It can also set the dark heart and a floor.
- `facade` is a plate of any outline and thickness (also the storey-high side walls); `frame` are open holes without a pane. `grown` enlarges openings as `window` does, so that grooves and ribs stop before the enlarged window.

### Drawings

Unchanged except: slope (1:100, grooves stop before the enlarged windows), street (sliding door drawn as fixed and moving leaf; at 1:500 one window less), stacked (at 1:500 one window less on the top box). The decisions of the model now say walls round an empty room instead of closed blocks (en and de).

### What remains

- The hearts are dark bodies 0.5 to 1.3 m behind the wall, no modelled rooms: one sees a strip of floor and then sepia. In the cellar of the stacked box the room is only 0.6 m deep at 1:50, because the slope of the site runs through the house behind it.
- Edges of the outer walls of the twin and the stacked house were eased by 0.05 m in plan; the cut walls meet in sharp corners (as the skin plates of the other six already did).
- At 1:500 a few windows on sides no drawing shows went (north and east sides of slope and stacked, one side of the twin) to stay under 40 % of 1:50; the stacked box also lost one bath window of its north side at 1:200. The corner house has a 0.12 m nib at its two slanted ground-floor corners at 1:500 (0.24 mm on paper).
- At 1:500 the sliding door of the street and corner house is one leaf that runs into the wall, because the count has no room for the fixed light.
- The floor finish exists only where a leaf opens; elsewhere the slab in the wall pigment lies behind the closed glass.
- Pictures: `st/aquarell/all.png` (1:50) and `st/aquarell/open.png` (one look into an opened leaf per house, pose `glazing-open`).
- Seen, not changed (it was so in the accepted look): on the garden house the top row of rhombi at 1:50 shows the pale parapet in its upper tips instead of the dark green.

## Later correction (2026-12-28)

Slope house, 1:50 and 1:100: the north wall of the low wing stood without its outer skin; `skin-bar-north` added. Only a view from behind shows it.
