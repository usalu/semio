# 🥪️ twin-cantilever-house: EPS shell, chosen windows, one pipe

Source: `../assets/twin-cantilever-house/author-twin-cantilever-house.py`. Subject and programme are kept (see `twin-cantilever-house.md`).

## What changed

- **Shell**: every exterior wall is 60 mm pigmented skin, 280 mm EPS, 60 mm inner skin; floors, roofs and the ground slab follow `shell.slab`. The soffits are the pigmented lower skin, from outer face to outer face. Every opening has a 30 mm concrete lining. Solid concrete is left in the foundation strips, stairs, stair-house kerb, heat pump plinth and pool. No render, mineral wool or 200 to 250 mm concrete is left, in names, texts or structure.
- **Corners**: the outer skin of the street and garden faces runs through and the side skin butts. Behind it the two bridge walls run from tip to tip, and the cross walls butt between them.
- **Bridge walls on walls**: both skins run down through two 400 mm wall lines (x 4.0 to 4.4 and 10.6 to 11.0) to the foundation. The kitchen and living passages moved north, so these lines are closed for 2.6 m and 1.9 m behind the garden support. Cross walls at z -3.0 and z 8.0. The lines are also modelled at 1:500.
- **Facade**: smooth concrete, one pigment #7f979c on every facade and soffit. The dark clad piers are gone; the garden front shows the two bridge walls as concrete piers.
- **Plan**: kitchen 19.08 m² (was 20.14), utility 6.48 (6.84), living 33.12 (34.56). Shaft of the master bath moved beside the new passage; desk and bed of child 2 rearranged; loggia level with the bedroom, with a seat.
- **Drawings**: layers in plans and sections at 1:50 and 1:100; elevations show one face without corner and soffit joints (`flush`); upper plan cut at 1.25 m so that the bath windows show; window chains taken from the openings; north arrow, chains and steps cleaned at 1:200 and 1:500.

## Windows (width x height, sill over floor, metres)

| Wall | Room | Size | Sill | Reason and axis |
|---|---|---|---|---|
| bridge east | child 1 | 0.6 x 0.6 | 0.90 | at the pillow |
| bridge east | hallway | 0.4 x 0.6 | 0.90 | light at the end of the hallway |
| bridge east | bathroom | 1.0 x 1.1 | 1.15 | middle of the room, high for privacy |
| bridge east | study | 1.6 x 2.5 | 0 | door to the east roof terrace, middle of the study |
| bridge east | master bath | 1.0 x 1.1 | 1.15 | between tub and basin, high for privacy |
| bridge east | master bedroom | 0.6 x 0.6 | 0.90 | beside the armchair |
| bridge west | child 2 | 0.6 x 0.6 | 0.90 | at the desk |
| bridge west | stair | 0.6 x 0.6 | 1.60 | eye level on the upper flight |
| bridge west | stair | 0.6 x 0.6 | 0.90 | arrival of the lower flight |
| bridge west | hallway | 1.6 x 2.5 | 0 | door to the west roof terrace, on the axis of the living window below |
| bridge west | master bedroom | 0.6 x 0.4 | 1.10 | evening light on the bed |
| bridge west | loggia | 0.6 x 0.6 | 0.90 | beside the seat |
| street | child 1, child 2 | 1.8 x 1.6 each | 0.90 | middle of each room, symmetric to the bar |
| street | shower bath | 0.8 x 0.8 | 1.60 | high; left jamb of child 1 above |
| street | hall | 1.8 x 2.4 | 0 | sidelight; jambs of child 2 above; front door on the axis of the bar |
| street | living | 2.8 x 0.8 | 1.60 | above the sofa, same width |
| east | kitchen | 3.2 x 1.5 | 0.90 | over the counter; edge on the axis of the study door |
| west | living | 4.4 x 2.4 | 0 | evening sun |
| garden | kitchen, dining, living | 3.0, 6.2, 4.0 x 2.4 | 0 | sliding doors to the veranda, between the bridge walls |

`beam_openings` asserts: closed 1.0 m on both sides of both supports, post at least as wide as the wider neighbour, chord 0.45 m, at most 0.6 m a side in the cantilevers. The two terrace doors stand in the back span, on the wall line, and are exempt from the chord rule. The small windows share one head line at 1.50 m, except the high one of the stair.

`daylight` asserts net glass of at least 1/10 of the floor in every habitable room: child 1 and 2 36 %, study 28 %, master bedroom 65 %, kitchen 71 %, dining 56 %, living 75 %. Baths 18 %. Pantry, cloakroom, utility and dressing room have no window.

## Pipe

One line of CHS 139.7 at one height (axis 1.03 m, top 1.10 m above the terrace) with four equal bends of 0.73 m (5.2 diameters): two at the balcony tip, two down onto a bolted base plate each. 13 posts of 42 mm (were 21 of 60 mm) in bays of 2.9, 2.6 and 3.1 m; glass flush in the axis below. `shell.pipe_faults` is asserted empty at 1:50, 1:100 and 1:200.

## Mass and structure

| | before | after |
|---|---|---|
| house, total | 659.8 t | 366.6 t |
| garden cantilever | 100.4 t | 54.0 t |

Section of both bridge walls: 4 skins of 60 x 3970 mm, A 0.953 m², I 1.251 m⁴. Tip deflection of the 7 m cantilever, uncracked, windows and rotation at the support neglected: 0.55 mm under self-weight, 0.82 mm with imposed load; bending stress 4.4 N/mm² with imposed load, above the mean tensile strength of C30/37 (2.9), so the skins will crack at the support and need more than one light mesh there.

## Proof

On the final file (md5 `fbfb1bd1cddacf1fc448029ce1b5bfce`):

`VALID file/twin-cantilever-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`

## Views opened

1:50: 3D from 35, 215, 145 degrees and cut, from 90 and 270 degrees, two views from below (the terrain hides most of the soffits); every plan, section and elevation, with enlargements of the ground floor plan, upper floor plan and section A. 1:100 and 1:200: 3D, both floor plans, section A, elevations (west at 1:100; north, south, west at 1:200). 1:500: 3D, cut, all drawings. The renders at 1:100 and 1:200 are from before the last drawing edits.

## What remains

- Reinforcement of the bridge walls at the garden support (see stress above) is named nowhere in the asset; the material text says one light mesh, as in the reference house.
- The foundation strips go only 0.35 m below the lawn, as before; frost protection is not modelled.
- The lettering of the utility room at 1:100 is touched by section line B-B; "up" of the stair lies on line A-A, as before.
- In 3D the butt joints of skins and soffit show as fine seams; the 2D elevations join them.
- The five styles of the house still show the old house and were not touched.
- Shared kit: not edited. Own helpers in the script: `patches`, `layer`, `backing`, `slab`, `flush`, `beam_openings`, `daylight`.
