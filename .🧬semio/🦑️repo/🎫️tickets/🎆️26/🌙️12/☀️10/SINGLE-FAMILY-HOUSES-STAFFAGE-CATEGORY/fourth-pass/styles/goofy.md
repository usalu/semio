# 🎈 Goofy: the Eight Houses of the Fourth Pass (2026-12-28)

Scripts `🧰️goofy/<slug>.py`, kit `house_kit.py` (new: `tower`, `relief`, `pane`, `rhombi`, `hexagons`, `rib`, `line`, `arch`), measuring aid `house-boxes.ts`. All eight are redrawn at 1:50, 1:100, 1:200 and 1:500.

## Counts and problems

State before the real openings; the present numbers stand in the last section. Every part was one solid and one shape in each of the three views, so one figure stands for all four numbers. Ceiling against 1:50: 75 / 60 / 40 %.

| House | Problems | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|---|
| garden-veranda | 0 | 107 | 74 | 51 | 28 |
| twin-cantilever | 0 | 92 | 69 | 55 | 36 |
| slope-cantilever | 0 | 124 | 84 | 56 | 31 |
| courtyard-pool | 0 | 111 | 79 | 51 | 36 |
| stacked-box | 0 | 81 | 60 | 42 | 32 |
| street-court | 0 | 171 | 107 | 64 | 33 |
| hillside-badminton | 0 | 246 | 171 | 91 | 66 |
| corner-football | 0 | 221 | 125 | 78 | 44 |

`check-styles-all.ts` prints `problems 0` and `schema.ts` prints `schema ok` for each file as it is. `house-look.ts` finds no issue at rest, in the pose `glazing-open` at 1:100 and in one clip at 1:200 (`swing` at 0.8 s for twin, slope and corner, else `doors-open` at 2 s).

## What carries the style

| House | Wit | Facade | Pipe |
|---|---|---|---|
| garden-veranda | argyle jumper under cherry pie roofs | green skin, strings of two fat cream rhombi | sunflower: plumb, three equal bends |
| twin-cantilever | two sky-blue whales with lit cream windows | smooth colour | cherry: four equal bends, foot to foot |
| slope-cantilever | wide corduroy under a sunflower lid | cocoa skin, upright cream ribs of uneven width | cherry: a quarter ellipse |
| courtyard-pool | honeycomb under one honey lid, no columns | cream skin, strings of sunflower hexagons | cherry: ring with one arc down on each side of the gate |
| stacked-box | three sticks of butter under cream lids | smooth sunflower | cherry: terrace corner, then up to the top box |
| street-court | larch timbers stuck into a cream block | irregular sunflower timbers, long and short | seven sky-blue half ellipses |
| hillside-badminton | log-dark stack on a green hill | cocoa skin, lying ink ribs in one list of heights | seven emerald hoops, plumb foot and half circle, open gables |
| corner-football | toadstool | cherry skin, staggered cream roundels, whole figures only | seven sky-blue half ellipses |

Windows stand at the places of the facts file; small ones grow with the scale and drop out at coarse scales, never back into a row.

## Looked at

- 3D at 1:50 from four sides, every house. 3D at 1:100, 1:200 and 1:500 from one side, every house.
- Elevation, front and plan at all four scales, every house; the three views of the open pose at 1:100.
- Found and fixed on the way: pipe of the garden house painted over its nose at 1:500; forecourt strip painted across the stacked boxes; askew panes of the corner house missing in the front view.
- Not opened: the clip pictures at 1:200. After the last small touches (slope 1:500, courtyard 1:500, hillside 1:200 and 1:500) only the drawings at 1:500 were opened again, not the 3D bodies, and hillside 1:200 not at all.

## Remains

- The masses of a house split by bone (box and nose) keep one thin seam line at the support.
- Glass is drawn see-through in 2D, so the edge of a glass guard shows across the panes behind it.
- `frames.ts` and `house-look.ts` write to `🗑️generated/goofy/` of the styles ticket, as before; the pictures of this pass there are deleted, the bone frames stay.

## Real openings

Every window, door and glazed front stands in a hole of its wall, with a dark room behind it. The drawings keep the outlines of the houses; what changed is the body, and the drawing of openings whose leaf slides.

### How it is made (`house_kit.py`)

- `hollow(mass, …)` turns a mass into a shell: `_run` lays the wall round the corners of the plan as two lofts in one plane, the wall itself, whose upper edge dips to the sill in every opening, and the lintels, which meet it under the roof rim. So the house keeps round corners, the openings have big round ones, and no plate edge shows at a corner, at the rim or on the ground. Houses with several storeys in one mass get one more loft per storey.
- `pane` registers a leaf; at the end the kit finds the wall it stands on, joins neighbouring leaves to one opening, sets the leaves back (0.10 m at 1:50, 0.11 m at 1:100, 0.13 m, 0.16 m) and lets a sliding leaf run in front of the fixed one. A leaf without a wall is reported by name.
- `_room` is a spool in ink: its foot is the floor, its neck the back wall, its head the ceiling; at 1:50 a cocoa floor lies in it. Depth 1.25 m behind wide openings, 0.75 m where a wall has small windows only, 0.56 m in the cellar of the stacked boxes, where the hill lies behind.
- `plate` cuts the windows of the free bridge walls beside the loggias; `void` draws the dark room behind a loggia leaf in 2D; `dig` leaves the terrain out of the rooms.

### Proof

`openings-check.py` (reads the written file only) sends rays through every leaf: nothing but glass in front, at least 0.08 m behind the wall face, 0.35 m empty behind it, no outer skin, no terrain in the room, no facade figure across it. Against the state before, it blocks 23 of 23 leaves of the slope house.

| House | Problems | Openings 1:50 / 100 / 200 / 500 | Blocked | Solids | Shapes per view |
|---|---|---|---|---|---|
| garden-veranda | 0 | 22 / 22 / 16 / 8 | 0 | 119 / 83 / 60 / 37 | 109 / 76 / 52 / 29 |
| twin-cantilever | 0 | 28 / 28 / 24 / 11 | 0 | 111 / 83 / 69 / 44 | 92 / 69 / 55 / 36 |
| slope-cantilever | 0 | 23 / 23 / 20 / 8 | 0 | 142 / 98 / 70 / 36 | 125 / 85 / 57 / 32 |
| courtyard-pool | 0 | 30 / 28 / 20 / 11 | 0 | 129 / 93 / 65 / 49 | 115 / 83 / 55 / 38 |
| stacked-box | 0 | 22 / 20 / 14 / 8 | 0 | 109 / 81 / 63 / 46 | 83 / 62 / 44 / 33 |
| street-court | 0 | 39 / 38 / 26 / 11 | 0 | 188 / 120 / 77 / 45 | 172 / 108 / 65 / 34 |
| hillside-badminton | 0 | 33 / 28 / 21 / 15 | 0 | 265 / 186 / 102 / 77 | 247 / 172 / 92 / 67 |
| corner-football | 0 | 36 / 36 / 28 / 15 | 0 | 229 / 132 / 90 / 56 | 222 / 126 / 79 / 45 |

### Changed beside walls and panes

- Fixed panes that lay behind a sliding leaf are split in two (courtyard hall, stacked cellar, corner dining room), or the open leaf would show glass, not a room.
- Slope: the body of the hill (`soil`, `hill-lawn`) is seven pieces instead of two down to 1:200, because the hill filled the living room (at 1:500 that wing has no window). Its outside and its drawing stay.
- Knobs and glints moved onto the leaves; one string of rhombi of the garden house (1:200) moved by 8 cm off a window; at 1:500 the swollen loggia windows of the stacked and the hillside house moved by 0.2 to 0.28 m off the round corner.

### Remains

- Solids at 1:200 of the twin house (62 % of 1:50, ceiling 60) and at 1:500 of the stacked boxes (42 %, ceiling 40) are a little above the part ceiling: a wall with a hole needs more bodies than a block. Shapes stay below.
- In the exact line drawing of the 3D body (`house-look.ts`) short ticks of a few centimetres remain at the upper corners of openings, where wall and lintel overlap.
- Edges of walls and sills are crisper than the old soap bars (corners in plan and openings stay round): the price of wall and lintel lying in one plane without a joint.
- Rooms are empty; from a very flat angle the inner face of a neighbouring wall shows beside the dark room.
- Glass is opaque in this style, so a room is seen through open leaves only.
