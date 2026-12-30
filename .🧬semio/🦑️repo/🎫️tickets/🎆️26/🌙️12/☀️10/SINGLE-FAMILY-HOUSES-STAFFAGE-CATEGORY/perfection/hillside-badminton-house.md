# hillside-badminton-house — third pass

Source: `assets/hillside-badminton-house/author-hillside-badminton-house.py` (the JSON is only ever regenerated). No independent audit of this house existed; the list below is my own audit of the published state of 21:20 (all twelve 1:50 sheets and three 3D views opened) plus the row of `third-pass.md`.

## 1 Defects and what was done

### Row of section E
- **Terrain seen from below, paper-thin topsoil over a black gap.** The terrain was eight soil blocks to −2.0 m with a 0.2 m lawn sheet. Now: datum 0.5 m below the raft (−0.85 m), three soil solids (hill west, hill east, the strip of the house with forecourt and pit) with closed underside and soil on every cut side, topsoil 0.3 m. The lawn of the slope is one solid (plus the island between house and garden stair), gravel, paving, asphalt one solid per connected surface. The lawn layer stands square to the slope; where it meets something upright the neighbour fills the wedge (soil lip, landing) so nothing is open. The "black" in the old picture is the lawn seen at 3° (camera 25°, slope 21.8°), shaded dark by the viewer; the geometry was closed there, and is closed now.
- **Seams between the storeys of one façade.** Insulation and render of each long side are one solid over all four storeys (stepped outline, tiny windows as holes, the gate of the roof as a notch); only the concrete bridge walls stay per storey (structure). The parapet is one ring, the coping one ring, the glass guard of the roof one ring.
- **Street front: garage and entrance composed with the tower.** The forecourt is no longer a 12 m pit beside the house: the two retaining walls carry on the side walls of the house (same plane, 0.4 m), rise with the slope and meet the soffit of the first box exactly at its front edge, so the boxes spring from the walls. Between them the entrance floor is one larch front in the grid of the loggias above: sectional garage door 3.6 m centred on the west half, entrance (larch leaf 1.1 m and a fixed light in one frame) in the east bay, all heads at 2.30 m. The loose canopy is gone (the box above covers the entrance by 3 m); the heat pump left the forecourt for the roof terrace.
- **Arch tunnel taller than the storeys.** 6.0 m is not needed: leisure play needs about 5 m over the net. The arches are now symmetric (the egg leaning to one side is gone), a superellipse of exponent 2.6, 4.9 m above the parapet: 5.25 m clear at the crown and 4.4 m over the side lines, against 3.85 m for a plain ellipse of this height.

### A Colour
Every material carries the colour of the family palette (28 materials). New ids for what one sees: `safety-glass` (railings), `coping`, `unit`, `door-leaf`, `ceramic`, `fabric`, `stone`, `white-steel`. The net is anthracite as in the palette. No insulation is visible outside at any scale: 1:100 and 1:200 have their render layer too, the soffits are render, every window and the garden door have a render reveal through the insulation, the gate of the roof has a sill plate.

### B Drawing language
North arrow (circle 8 mm, dart needle, half filled, N at the tip), lettering 2.5 / 2.2 / 1.8 mm, ticks 1.5 mm at 45°, chains 10 mm from the drawing and 7 mm apart (openings, partitions, overall, on two sides), level triangles, one diagonal break line and a walking line from dot to arrow with "up" at the dot, flight above the cut dashed, sliding leaves with arrows, tiny windows above the cut plane dashed between their jambs, the sectional door with its dashed track, furniture filled in its material, the car and bicycles dashed. Partitions are white with a cut outline (the masonry hatch is gone), 1:200 and 1:500 are solid black. The surroundings are filled (lawn, paving, gravel, soil with hatch) and end without a frame (paper masks). Elevations: one heavy ground line with a 0.4 m soil strip and lawn edge, nothing below ground but the dashed outline of entrance floor and forecourt in the side views; the valley front stands before the hill as a pale face. Sections: soil hatched and pale, poché dark, furniture beyond in the thin pen. Titles at most 24 characters.

### C Terrain
See above. Site as a garden: driveway and entrance path between three front lawns, a path from the forecourt to the foot of the garden stair, a 0.4 m gravel strip along both long walls of the house, gravel under the veranda, the veranda posts on concrete pads.

### D Logic
1. Walk: street → driveway or path → step of 0.10 m → entrance → stair or lift to every floor → garden door → veranda → lawn; garden stair (60 risers, three landings, steel handrail) → landing → veranda, or → steel stair (18 risers of 178 mm, glass on both sides, handrail on the wall) → gate → roof terrace → net door → court. The court stair used to run across the north façade over the garden door (2.4 m under its stringer); it now climbs along the east side from the landing of the garden stair. Guards: the roof has a glass guard all round (before: only round the terrace, the net was the only thing between court and a 12 m drop); the retaining walls carry glass where the drop into the forecourt exceeds 1.0 m (the lawn lies 0.2 m below their top); beyond that the wall of the first box stands in the way. No other edge lies within 1.0 m of walkable ground.
2. Openings: the validator's `house-model-*` checks pass; the tiny window of the WC in the north wall and the fixed light of the entrance are in the layout.
3. Floors and roofs: unchanged, checked by the validator.
4. Supports: arches on base plates with four bolts on the parapet; veranda posts on pads; stair stringers on the landing block and on brackets.
5. No swing.
6. No toilet lies in the axis of a door any more (WC of the living floor rearranged); rooms without daylight are named in section 4.
7. Composition: the tiny windows keep one 1.5 m grid; an axis is left out in every row when something meets the wall on a storey that has the axis; a row of one window is left out (the lonely window of the ground floor is gone). The north front has the glazed garden door and the WC window, free of the stair.
8. Furniture: every fixture of the 1:50 plans exists as a body in the 1:50 model (beds, tables, chairs, sofas, cupboards, sanitary ware); the two desks no longer read as one table through the party wall.

## 2 Programme

| Storey | FFL | Rooms (m²) |
| --- | --- | --- |
| Entrance floor | −3.00 | Entrance hall 14.9, WC 2.2, lift 2.9, garage 22.7, technical room 10.0 |
| Ground floor | ±0.00 | Child's room 17.1, guest room 17.1, corridor 8.6, shower room 7.0, lift 2.9, storage 9.0, loggia 15.8 |
| First floor | +3.00 | Parents' room 29.2 with bathroom 7.0, child's room 19.1, corridor 11.7, bathroom 6.3, lift 2.9, laundry 9.0, loggia 15.8 |
| Second floor | +6.00 | Living 57.7, cooking 25.5, dining 25.5, corridor 11.0, pantry 7.0, WC 4.2, lift 2.9, storage 2.2, loggia 15.8, veranda 51.1 |
| Roof | +9.15 | Badminton court 13.40 × 6.10 m under the net, roof terrace with lift overrun and heat pump, gate to the steel stair |

PROOF


## Third pass

Design changes (all in `author-hillside-badminton-house.py`):

- **Garage door (1:50):** the five larch boards sit in front of a continuous 20 mm larch lining, so the 10 mm joints no longer open onto the garage. That was the outline the south elevation had and the body did not (x −3.845 m, y 1.949 m).
- **Court stair (1:200, 1:500):** built from two stringers, treads and landing like the fine scales (members at the printable thickness; at 1:500 every third tread) instead of one solid wedge. The open risers of 1:100 against the solid wedge were the 285 mm of the cross-scale rule; the wall-side glass now stands on the wall stringer at 1:200 (was 20 mm off the cladding).
- **Court door (1:200):** posts, head and net leaf in the north gable, as at the fine scales.
- **Roof gate:** hangs on two steel hinges on the railing at 1:50; at 1:100 the leaf runs to the railing on the hinge side.
- **Thermal:** the veranda table and benches were in region `interior` although they stand outdoors (the leak); they are now `veranda`. `areas.json` restated from the measurement at 1:50: railings 187.8, site-walls 96.3, heat-pump 3.3, interior 2016.1, veranda 161.0, terrain 2204.9 m² (others within a few m²). The thermal interior of 1:100 has eight room bodies per storey (1658.6 m²) to stay within 30 % of it.
- New helper `far-hillside-badminton-house.ts`: boxes where the outlines of two scales lie far apart, as the cross-scale rule measures it.

Proof (`🗑️generated/chain`):

```
VALID file/hillside-badminton-house (file as it is): schema 0, validateAsset 0, checkVolumes 0
1:500 … elevation iou 1.000 h 0.0000 | front iou 1.000 h 0.0000 | plan iou 1.000 h 0.0000 PASS
1:200 … elevation iou 1.000 h 0.0000 | front iou 1.000 h 0.0075 | plan iou 1.000 h 0.0000 PASS
1:100 … elevation iou 1.000 h 0.0000 | front iou 1.000 h 0.0037 | plan iou 1.000 h 0.0000 PASS
1:50  … elevation iou 1.000 h 0.0019 | front iou 1.000 h 0.0019 | plan iou 1.000 h 0.0000 PASS
hillside-badminton-house PUBLISHED
```

Remains: the styles (another agent). The court door frame is still absent at 1:500 (inside the tolerance). The contact sheet was looked at before the stair of 1:200/1:500 changed; those two scales were checked by the rules only.

- 🏷️ Room lettering clear of fittings, door swings, garage track and lift car outline (turned or 1.8 mm where needed). 🛡️ Forecourt glass guards now run the whole retaining walls on their drop side, 1.05 m above the wall top.
