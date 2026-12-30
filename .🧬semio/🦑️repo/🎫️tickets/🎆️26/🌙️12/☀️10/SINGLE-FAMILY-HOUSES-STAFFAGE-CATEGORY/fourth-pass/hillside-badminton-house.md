# 🥪️ hillside-badminton-house: EPS shell, lying ribs, chosen windows, seven arches

Source: `../assets/hillside-badminton-house/author-hillside-badminton-house.py`. Subject, programme and room sizes are kept (see `hillside-badminton-house.md`).

## What changed

- **Shell**: every wall, also in the hill, is 60 mm pigmented skin with 30 mm ribs, 250 mm EPS, 60 mm inner skin; under the ground the ribs are left out and a 30 mm recess stays between skin and soil. Floors, raft and roof follow `shell.slab`. The parapet is the wall shell carried on (400 mm, was 300 mm of concrete). Solid concrete is left in the stairs, the walls of stair, lift and garage, the retaining walls and the footings; the walls between the bedrooms are stud partitions.
- **Corners**: the skins of the valley fronts and of the hill wall run through, the side skins butt; EPS and inner skins butt behind. Every soffit is the pigmented lower skin from outer face to outer face and turns up where the storey below begins, so that its EPS is closed. Openings and the gate of the roof have a 30 mm lining; concrete edges close the EPS round stair well and lift shaft.
- **Boxes on boxes**: the bridge walls of all storeys lie in two planes; both skins stand on both skins below, down to the raft.
- **Facade**: one list of rib heights (`courses`) for the whole house, so every rib turns the corners at its height; plinth, soffit edge and floor lines are fixed stops; 60 mm smooth margin round openings; ribs under the ground are left out. No larch front any more; garage door and front door stay larch.
- **Drawings**: skins, EPS and concrete of a cut are merged per layer without seams; side elevations show one face without corner joint; a chain for the east windows; section A moved to x 3.375 and C to z 1.62 so that figures stand clear.
- **Garden stair**: one straight handrail per side from the first riser to the landing with nine posts each (was four pieces on one side).

## Windows (width x height, sill over floor, metres)

| Wall | Room | Size | Sill | Reason and axis |
|---|---|---|---|---|
| east, ground floor | loggia | 0.6 x 0.6 | 0.80 | beside the chair, towards the garden stair |
| west, first floor | loggia | 0.6 x 0.6 | 0.80 | beside the chair, evening sun |
| west, first floor | parents | 0.4 x 0.4 | 1.20 | over the middle of the headboard |
| west, first floor | parents | 0.8 x 1.2 | 0.80 | between bed and wardrobe; right jamb of the kitchen window above |
| west, first floor | parents' bath | 0.6 x 0.6 | 1.40 | high over the WC |
| west, first floor | laundry | 0.6 x 0.6 | 1.40 | beside the washing machine |
| east, first floor | child | 0.8 x 1.2 | 0.80 | between bed and wardrobe, on the axis of the dining table above |
| east, first floor | bath | 0.8 x 0.6 | 1.40 | high over the middle of the tub |
| east, first and second floor | corridor | 0.6 x 1.2 | 0.80 | end of the corridor, beside the stair, one axis |
| both, second floor | loggia | 0.6 x 0.6 | 0.80 | beside the chairs |
| west, second floor | living | 0.6 x 0.6 | 0.80 | at the armchair |
| east, second floor | living | 0.6 x 0.6 | 1.10 | over the sideboard |
| west, second floor | kitchen | 3.0 x 1.0 | 1.05 | along the worktop with the sink |
| east, second floor | dining | 2.4 x 1.3 | 0.70 | as long as the table and on its axis |
| north, second floor | WC | 0.6 x 0.6 | 1.40 | middle of the room |

`check_beams` asserts: closed 1.0 m on both sides of the support, at most 0.6 m a side in the cantilever, post at least as wide as the wider neighbour, chord 0.45 m over and under, sill 0.3 m over the ground, no partition or tall furniture in front. The large windows of kitchen and dining stand in the back span.

`check_daylight` asserts net glass of at least 1/10 of the floor: ground floor rooms 52 %, parents 34 %, child 51 %, living 32 %, dining 11 %, kitchen 11 %. No window, and no living room: garage, technical room and WC of the entrance floor, shower room, corridor and storage of the ground floor, pantry and storage of the second floor.

## Pipes

- **Arches**: seven of one line, CHS 139.7: 0.60 m plumb, half circle of 4.30 m radius, 0.60 m plumb; every 2.70 m; base plates 320 x 200 mm across both skins of the parapet. Height 4.90 m as before; 3.9 m clear over the side lines (was 4.4 m with the superellipse).
- **Purlins and net**: five straight purlins CHS 48.3 on the inner side, the ball net as mesh between them. Both gables are open.
- **No gate**: with both gables open a frame has no purpose; the walk from the stair head to the court is free.
- `shell.pipe_faults` is asserted empty for the arch at 1:50, 1:100 and 1:200.
- **The dark bar** in the middle was the badminton net, modelled as a solid sheet. It is now a mesh with a light tape on top. The dark leaf in the old north gable was the sheet of the gate net; it is gone.

## Mass and structure

| | before | after |
|---|---|---|
| house, total | 929.2 t | 507.2 t |
| cantilevers ground / first / second floor | 33.1 / 45.8 / 112.4 t | 18.7 / 18.8 / 63.4 t |

Sections of the two bridge walls (four 60 mm skins): 3.00 m high A 0.720 m², I 0.540 m⁴; second floor 3.99 m high A 0.958 m², I 1.270 m⁴. Tip deflection of the 6 m cantilever 0.64 mm with imposed load (uncracked, windows and rotation at the support neglected).

Everything beyond a support, taken by the walls from its soffit to the parapet:

| support | dead / imposed moment | depth | stress, uncracked | upper chord per wall |
|---|---|---|---|---|
| second floor, z 3 | 1867 / 1134 kNm | 3.99 m | 4.7 N/mm² | 8 bars of 16 mm |
| first floor, z 6 | 4010 / 2367 kNm | 6.99 m | 3.3 N/mm² | 6 bars of 20 mm |
| ground floor, z 9 | 6705 / 3798 kNm | 9.99 m | 2.6 N/mm² | 8 bars of 20 mm |

The largest set, **8 bars of 20 mm** in the parapet of each bridge wall, is named in the material text and in the structural assumption, en and de. The stress at z 3 and z 6 is above the mean tensile strength of C30/37 (2.9), so the skins crack there and the bars are needed.

## Proof

On the final file (md5 `d943753be3f1fddf6d2c5956efa74cba`):

`VALID file/hillside-badminton-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`

## Views opened

Final file, 1:50: 3D from 35, 215 and 300 degrees and the cut, section C, north elevation. Before the gate frame was removed: all floor plans, sections A and B, the other elevations, the roof plan. Coarser scales, before the last small edits: 1:100 3D (one from below, showing the soffits), first floor plan, section A, east elevation; 1:200 3D, ground and second floor plan, section A, south elevation; 1:500 3D (before the purlins), site plan, east elevation. The other coarse drawings were checked by the rules only.

## What remains

- Open gables: a shuttle can leave towards the valley; persons are held by parapet and glass guard (1.05 m).
- The corridor window lights the stair; the stair well has no window of its own, because the layout rules accept openings only in walls of rooms.
- At 1:200 the number of the small storage on the second floor touches its door swing, as before.
- The styles of the house still show the old house and were not touched. `v.sh` and `views.sh` of the asset point to the repository, not to this working copy.
- Shared kit: not edited. Own helpers in the script: `courses`, `lying_ribs`, `layer`, `lined_wall`, `stepped`, `layered_walls`, `layered_floors`, `solid_shell`, `check_beams`, `check_daylight`, `support_moments`, `hanging`, `arch_line`, `merge_faces`.
