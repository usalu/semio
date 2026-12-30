# 🥪️ corner-football-house: EPS shell, chosen windows, arches of one curve

Source: `../assets/corner-football-house/author-corner-football-house.py` with `plan.py`, `model.py`, `kernel.py`, `drawings.py`. Subject and programme are kept (see `corner-football-house.md`).

## What changed

- **Shell**: every outer wall is 30 mm relief and 60 mm skin (pigment #d6b3a0), 250 mm EPS, 60 mm inner skin; floors, roof and ground slab follow `shell.slab`; both overhangs have a deeper core over the pigmented soffit skin. Openings have a 30 mm concrete lining; void and stair wells have 60 mm concrete edges. The inner bearing walls are shells too (spine 250 mm, two cross walls 200 mm). Solid concrete: stairs, foundations, pool, and a rib in each slab over the spine line.
- **Corners**: north and south wall are one solid per layer from foundation to parapet and from end to end. All ends at the two slanted planes are true mitres per layer (closed polyhedra, asserted); the wedge pieces are gone, and the slanted upper front is now one plane from corner to corner. The cross faces butt behind the outer skin; EPS and inner skins meet in their own planes.
- **Load path**: both skins of the bridge walls stand on the skins of the ground storey walls in the back span and on the east and the slanted entrance wall. The spine wall runs to the west end; its door over the support moved into the dressing room, which is now the way into the parents' suite.
- **Facade**: roundels of 0.56 m on a staggered field of 0.80 x 0.66 m, sunk 30 mm, 16 sides, rows at the same heights round the house, whole figures only, on north, south, east and entrance facade, at 1:50 and 1:100. A window of 0.60 m takes the place of one roundel. The slanted upper front has only bands of 0.55 and 0.65 m and stays smooth.
- **Rooms**: dressing 12.5 m² (9.7), master bath 8.0 (10.8), dining 34.7 (31.1), living 28.8 (32.3), children 20.7 each (20.9).

## Windows (width x height, sill over floor, metres)

| Wall | Room | Size | Sill | Reason |
|---|---|---|---|---|
| bridge north | child 1 | 0.6 x 0.6 | 0.94 | at the pillow |
| bridge north | bathroom | 1.4 x 1.26 | 0.94 | over the tub |
| bridge north | laundry | 0.6 x 0.6 | 0.94 | at the sink |
| bridge north | WC | 0.6 x 0.6 | 1.60 | above eye level |
| bridge north | playroom | 1.4 x 1.26 | 0.94 | middle of the desk |
| bridge north | terrace | 0.6 x 0.6 | 1.60 | beside the climbing pitch stair, fixed glass |
| bridge south | loggia east | 0.6 x 0.6 | 0.94 | at the bench, fixed glass |
| bridge south | child 3 | 0.6 x 0.6 | 0.94 | at the pillow |
| bridge south | corridor | 0.6 x 0.6 | 0.94 | window seat |
| bridge south | dining void | 2.2 x 1.92 | 3.53 | high light, axis of table and glass wall |
| bridge south | master bath | 0.8 x 1.26 | 0.94 | over the tub |
| bridge south | master bedroom | 0.6 x 0.6 | 0.94 | middle of the sofa |
| bridge south | master loggia | 0.6 x 0.6 | 0.94 | at the lounger, fixed glass |
| ground north | shower room | 1.4 x 0.6 | 1.55 | high, street side |
| ground north | WC | 0.6 x 0.6 | 1.55 | under the WC above |
| ground north | office | 1.4 x 1.2 | 0.95 | desk, under the playroom window |
| ground south | kitchen, living | 1.4 x 2.4 each | 0 | sliding, symmetric to the table axis |
| ground south | dining | 3.8 x 2.4 | 0 | sliding, table to pool |
| east | kitchen | 1.4 x 2.4 and 2.2 x 1.45 | 0 and 0.95 | terrace door; over the sink |
| east | corridor | 0.9 x 2.4 | 0 | garden door |
| east | guest room | 1.4 x 1.45 | 0.95 | |
| entrance | office, hall, living | 1.4, 1.4, 3.0 x 2.4 | 0 | forecourt; arrival; view to the swing |

13 windows in the bridge walls instead of over 60. `beam_faults` is asserted empty: at most 0.6 m a side in both cantilevers, 1.0 m closed on both sides of every support, posts as wide as the larger neighbour, chords of at least 0.45 m measured on the wall beam (2.75 to 7.85 m). `daylight` asserts net glass of at least 1/10 of the floor in every habitable room; the smaller shower room and master bath reach it with the gross opening only.

**Glass wall of the dining room**: made smaller. Two storeys high it cut the lower chord of the south bridge wall 3 m behind its support and left a beam of 2.25 m. Now the ground storey has 3.8 m of glass under the beam and the void a window of 2.2 m between chords of 0.93 and 2.25 m. Hand estimate beside it (design shear about 0.5 MN per wall): 7 cm² for the frame action plus 15 cm² of global tension, against 39 cm² if the chord bars run past the window.

## Pipes

Seven identical arches CHS 114.3, half an ellipse 14.8 m wide and 2.84 m high, plumb from bolted plates on both parapets, 3.7 m apart, smallest radius 1.09 m (9.5 diameters); ridge and two purlins at equal lengths; the net 80 mm inside them. One gate frame, one stair guard and one handrail, each a single bent line that ends on plates, floor or a wall plate. Rails and stubs of the net are gone. `shell.pipe_faults` is asserted empty for all four lines at 1:50, 1:100 and 1:200.

## Mass and structure

| | before | after |
|---|---|---|
| house, total | 1309 t | 780 t |
| west cantilever | 282.8 t | 146.3 t |

- Both bridge walls: 4 skins of 60 x 5100 mm, A 1.224 m², I 2.653 m⁴; 35 % of I used in the rig.
- Moments over the west support, both walls: 5741 kNm permanent, 3794 kNm imposed. Edge stress uncracked 9.2 N/mm², above the 2.9 of C30/37: the chord cracks and needs its bars.
- `shell.chord`: 35.8 cm² per wall, **8 bars of 25 mm** (39.3 cm²), half in each skin; named in material and structural assumption, en and de, and asserted. The spine wall is not counted.
- Tip deflection of the 8 m cantilever, own estimate without rotation of the support: 1.7 mm uncracked, 5.0 mm with 35 %.
- **Roof with the pitch**: 0.55 m deep, 0.47 m of it structure, largest clear span 7.2 m (between the cross walls over the dining hall; 7.1 m from bridge walls to spine). With 5 kN/m² its lower skin needs 4.6 cm²/m, more than the mesh Q188A (1.9): bars of 10 mm every 150 mm, named in the texts.

## Proof

On the final file (md5 `90ad3b135a8d5f45cafb849de07c170d`):

`VALID file/corner-football-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`

## Views opened

1:50: 3D from 35, 145, 215 and 300 degrees, from below, and cut; both floor plans, roof plan, sections A, B, C, four elevations. 1:100: both floor plans, section B. 1:200: 3D from 35 degrees, all drawings. 1:500: all drawings. After the last change (frames of the sliding doors 70 mm deeper, structure list) only the 3D from 145 and 215 degrees and the ground floor plan at 1:50 were opened again.

## What remains

- The shear between the two skins of the roof (about 46 kN/m, 0.11 N/mm² in the EPS) needs ribs or ties; only the rib over the spine is modelled.
- Not opened: 3D at 1:100 and 1:500, the other drawings at 1:100, German lettering.
- The high window of the dining void is not in the layout block, which cannot name a void.
- At 1:200 the room legend of the ground floor crosses the terrace edge, at 1:500 the height chain lies on the wall edge, as before.
- The five styles still show the old house and were not touched.
- Shared kit not edited. Own helpers: `kernel.py` `Face`, `mw`, `triangulate`, `mitred`; `plan.py` `openings`, `beam_faults`, `roundels`; `model.py` `outline`, `facade`, `bearing`, `slabs`, `arch`, `spread`, `pipes`.
