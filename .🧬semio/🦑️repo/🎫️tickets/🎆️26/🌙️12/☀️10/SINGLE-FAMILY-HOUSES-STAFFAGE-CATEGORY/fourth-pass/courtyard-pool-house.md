# 🥪️ Courtyard Pool House: EPS Shell, Chosen Windows, One Pipe

Script `../assets/courtyard-pool-house/author-courtyard-pool-house.py`, candidate `🔣️.json` beside it.

## What changed

- **Shell.** Walls 400 mm: hexagons 30, skin 60 (ivory #e0d4bc), EPS 250, inner skin 60. Floors, roof, cellar walls and slab, plinth, veranda canopy, door canopy, parapets and balcony kerb are the same shell. The cheeks of the loggia are 300 mm (EPS 150) so that its glass keeps 60.7 % of the front. Solid concrete remains in stairs, pier, strip footings, thin cellar partitions and pool.
- **Corners.** Every layer of a wall states who owns each corner, outer and court corners alike. The canopy edge is one band per layer round the court. Openings, stair well and balcony gate are lined. Both skins of a wall stand on both skins of the plinth.
- **Levels.** Lower skin of the floor 0.34 to 0.40, in one line with the soffit of the cantilever and the top of the plinth; the cellar is 2.44 m high (was 2.60).
- **Facade.** Hexagons 0.36 x 0.64 m in seven rows at the same heights round the house, one row on the canopy edge. They leave out openings, corners, decks and the line of the stair; none stands alone. At 1:50 and 1:100 only. The frame of the loggia stays smooth.
- **Canopy.** No columns: the two skins of the roof run out 2 m over the court wall.
- **Stair.** One straight flight of 18 risers (185 / 270 mm) without a landing; one concrete pier under its head; bowed prop gone.
- **Drawings.** Bent glass shows no facets. Section C moved to x = 18.62, through both loggia windows.

## Windows (sill over the floor)

| Wall | Room | Size (m) | Sill | Reason |
|---|---|---|---|---|
| cantilever, court | loggia | 0.6 x 0.6 | 0.8 | beside the two armchairs, eye height sitting |
| cantilever, court | loggia | 0.4 x 0.6 | 1.3 | standing at the glass rail, view down to the pool |
| cantilever, garden | loggia | 0.6 x 0.6 | 0.8 | beside the new lounger |
| north | corridor | 0.8 x 2.4 | 0 | end of the corridor, on its axis |
| north | study | 2.8 x 1.45 | 0.95 | over the desk, on the axis of desk and room |
| north | pantry | 0.8 x 0.9 | 1.5 | over the worktop, on the axis of the room |
| north | kitchen | 5.6 x 1.45 | 0.95 | along the worktop, on the axis of the room |
| west | child 1, child 2 | 1.6 x 1.5 | 0.9 | over each desk, mirrored about the partition |
| west | bath, master bath | 1.4 x 0.9 | 1.5 | over the tub, high sill for privacy, on each room axis |
| south | master bedroom | 3.8 x 2.4 | 0 | garden view, on the axis of the arm |
| court, both arms | corridor, master, living (two) | 3.0 x 2.4 | 0 | the same pair on both arms, ending 1 m before the support |
| court, bar | corridor, hall, dining | 10.7 x 2.4 | 0 | glazed front in fields of 1.05 m, slider in the hall |
| east | kitchen | 2.0 x 1.5 | 0.9 | end of the kitchen, on its axis |
| east | dining | 2.6 x 2.4 | 0 | slider on the axis of the table bay |
| east | living | 1.8 x 2.4 | 0 | slider to the morning terrace |

The script asserts size, post, chord and closed support for the bridge walls, and a glazed area of at least 1/10 of the floor for every indoor room with a window (least: master bath 0.10, bath 0.12, pantry 0.12). WC and laundry have no window.

## Pipe

One telemagenta line of 89 mm that belongs to the roof balcony alone: level at 5.36 m round its open sides with four plan bends, and at both sides of the gate the same arc down, plumb, onto a base plate on the coping; the two arcs mirror each other. All six bends have the radius 0.8 m; for that the rail rose by 0.10 m (top of the pipe 1.20 m over the deck). The gate is 1.0 m clear between the parapet ends. The script asserts `pipe_faults` empty and bends = plan corners + 2 at all four scales. Below it stands glass as guard, no posts.

The outer stair has its own guard: 12 mm frameless glass clamped to the side of the flight and round the open side of its head, and one straight galvanised steel handrail of 40 x 40 mm, parallel to the pitch, one mitre, level at the head, square ends. It is not in `building.pipes`. The head grew to 1.65 m, so that the drop begins only where the guard beside the gate has its full height. The entrance steps have no rail.

## Numbers

- Mass 1155.8 t before, 738.0 t after (building, pool with water, veranda).
- Bridge walls: two of two 60 mm skins, 4.05 m deep: A 0.97 m2, I 1.33 m4. Hand estimate with 28.7 t own weight, live load and snow (about 104 kN/m): edge stress 1.3 MPa, tip deflection 0.15 mm uncracked (bending 0.08, shear 0.07); limit span/250 = 16 mm.
- Reinforcement: characteristic moments at the support 584 kNm permanent and 270 kNm imposed; `shell.chord` asks 4.1 cm2 per wall and gives **4 bars of 12 mm per bridge wall**, two in each skin. The script asserts that this result and the texts agree; named in the material and the structural assumption, en and de.
- U: wall and roof 0.13, soffit 0.09 W/m2K.
- Solids 1228 / 1087 / 146 / 102.

## Proof

`VALID file/courtyard-pool-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`

## Opened

- After the change of the pipe: 3D at 1:50 from 215:22 and 125:28 and close to the gate from two sides; at 1:50 the east, south and west elevations, sections A, C and D, ground floor and roof plan.
- Before it (shell and windows as now): 3D from several sides, from below, cut, and at 1:100, 1:200 and 1:500; all eleven drawings at 1:50; at 1:100 and 1:200 ground floor, section A and east elevation; the site plan at 1:500.

## Remains

- The master bath meets the daylight share with almost no reserve.
- Not opened: the other drawings at 1:100, 1:200 and 1:500, and the German lettering.
- The style renditions still follow the old house and were not touched.
- Removed `pane-strokes-courtyard-pool-house.py` (its subject, the 0.4 m window rows, is gone); `glass-share-courtyard-pool-house.py` and `distinction.json` follow the new house.
