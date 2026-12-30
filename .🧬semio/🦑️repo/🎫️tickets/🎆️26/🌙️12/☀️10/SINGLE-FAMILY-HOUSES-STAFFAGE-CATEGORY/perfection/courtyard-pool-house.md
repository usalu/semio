# 🏊️ Courtyard Pool House: third pass

Script `../assets/courtyard-pool-house/author-courtyard-pool-house.py`, candidate `🔣️.json` beside it. Helpers kept: `views-courtyard-pool-house.sh` (3D sheets), `proof-courtyard-pool-house.sh` (full proof in a loop).

## State found

The second wave was cut off inside `envelope()`: the loop over the mullions reused the name `c` of the render coat, so every wall after the court front was built with a coat as deep as a mullion station (walls of 14 m depth, hatch over the whole court). Script and JSON agreed, both broken. Fixed first.

## Redesign (plan, x from north to south, z from west to east)

| was | is |
|---|---|
| Night arm: bath, child 1, child 2, master bath, master; the two baths 7 m apart, beds under the windows | Child 1, child 2 (mirrored about their partition, beds on the partition, desks under the windows, wardrobes on the end walls), then bath and master bath back to back on one shaft, then master bedroom. Shafts also in laundry (over the technical room) and WC (on the kitchen wall); the WC is ventilated through its shaft, the pantry keeps the north window. |
| Hall 27.4 m² with a bay to the dining room | Hall 22.8 m² (6.7 × 3.4 m with the cellar stair of 4.5 m² in it, 2.4 m wide beside the stair): coat wall, sideboard along the balustrade, a sliding door to the veranda on the entrance axis. The bay belongs to the dining room (30.5 m²) with a sideboard. Measured refutation of "empty hall": 18.3 m² of floor, the way from the door to the court and to both arms. |
| Court front of the bar: three windows between four piers of different width, no door from the hall | One glazed front of 10.7 m in fields of 1.05 m (corridor 3, hall 1 + sliding door 2.45 m, dining 4) between two piers. Both arms show the same pair of 3.0 m openings to the court (8.0 to 11.0 and 12.8 to 15.8). |
| East façade: 10 m blind behind the roof stair, stair foot beside the lawn | Morning terrace of 5.8 × 2.6 m in front of dining (slider 2.6 m) and living room (new slider 1.8 m), kitchen window north of it. The roof stair starts on that terrace (19 risers of 175 mm, landing, head platform at the roof terrace gate), stands on a pier and a bowed magenta prop with footing, over a paved strip. The roof terrace is reached from the house through either slider. |
| North: six openings of five kinds | Slit of the corridor, band of the study (2.8 m), door under its canopy, pantry window, band of the kitchen (5.6 m): one head at +2.40, the two bands one sill at +0.95. |
| West: high, window, window, high | Two bedroom windows of 1.6 m, two high bathroom windows of 1.2 m, heads aligned. |
| Two tiny windows in the supported part of each bridge wall that the layout did not know | Gone; the five of the cantilever stay, each a layout opening. |

## Third-pass items

- **A, G colour**: 25 materials, each with the family colour (`render` and `insulation` split, `roof-gravel`, `frame`, `steel`, `appliance`, `furniture`, `textile` #d9d4c7 (new meaning: upholstery), `ceramic`). The outer coat of every wall, the fascia, the parapet and the soffit are `render`; the wool is hidden behind it at every scale. Every filled shape of the drawings names its material (furniture symbols and the ground included).
- **B, I drawing language**: north arrow (ring 8 mm, needle, half filled, N at the tip, top right), room names 2.5 mm, areas, dimensions and levels 1.8 mm, terrace names 2.2 mm on masks, ticks 1.5 mm, chains 10 mm off and 7 mm apart (openings, rooms, overall; wings on two more sides), levels spread on leaders, stairs with dot, "up", arrow to the highest riser and handrail, partitions white, poché black at 1:200 and 1:500, titles of at most 28 characters. Plans: lawn, gravel, paving, larch and water filled, the ground masked at the crop without a frame. Elevations: no block below ground: lawn edge, soil strip of 0.4 m with hatch, heavy ground line, cellar dashed, glass in the glazing colour, far outlines thinner at 1:50 and 1:100.
- **C terrain**: datum −2.90 (0.5 m below the cellar slab). One ring of soil round the house without a joint, strata only inside it; one lawn; gravel strips of 0.4 m along the outer walls; path, paved strip under the roof stair, pool terrace.
- **D logic**: 1 walk checked in the cut model: path, six risers, door, hall, both arms, three ways to the veranda, four risers to the pool terrace, terrace steps to the garden, roof stair to the gate. Guards: roof terrace glass from the parapet (4.48) to the rail (the audit's 0.28 m gap was the parapet of 0.30 m, measured: solid `parapet` from 4.15 to 4.45 on all four sides, open only at the gate), stair glass 0.10 m over the nosings, second handrail at the entrance. 2 openings: layout and walls come from one list. 3 floors and ceilings: every room, cellar now with a floor finish. 4 feet: the ten canopy pipes on base plates with four bolts on concrete piers through the deck, the stair prop on a plate with bolts on a footing flush with the paving, the pier down to the frost line. 5 no swing. 6 see the table. 7 see the table. 8 furniture: every fixture of the layout is a solid at 1:50 on its footprint (beds with pillows, tables with legs, chairs with backs, sofa, kitchen, sanitary ware, shafts).
- **E row**: stair foot, guard gap, hall, roof terrace access, south front of the bar, north wall: above. Mass: the 7410 t were the soil of the plot; the mass now counts the building, pool shell and veranda: 1156 t.
- **Audits**: model 1 refuted (parapet), 2 fixed, 3 fixed (row removed), 4 low. Plans 1 see hall, 2 fixed (shafts), 3 fixed, 4 moved with the bath (shower beside the door swing, clear by 0.1 m), 5 the corridor end is lit by the slit window and serves the door of child 1 (dead end 0.2 m), 6 fixed, 7 the gallery slider stays: the corridor is the glazed gallery of the night arm.

## Programme

| Storey | Rooms (m²) |
|---|---|
| Ground | Entrance hall 22.8, WC 4.4, pantry 4.4, kitchen 23.7, dining 30.5, living 48.2, loggia 14.4 (outside), corridor 18.5, child 1 12.9, child 2 12.9, bath 8.2, master bath 9.8, master bedroom 21.3, study 11.8, laundry 8.4 |
| Cellar | Corridor 19.8, storage 21.1, hobby 23.4, cellar 21.3, technical 20.5 |

Circulation 41.3 of 237.6 m² net: 17.4 %.

## Proof at the final file (2026-12-24, 00:56 to 01:00)

- `VALID file/courtyard-pool-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`
- Silhouette gate: 1:50, 1:100, 1:200, 1:500 each `PASS` (IoU 1.000 in elevation, front and plan; Hausdorff at most 0.0075 m).
- Check CLI: `✓ courtyard-pool-house (1/1)`, all 45 drawings and views suitable under office-laser.
- Published: `published courtyard-pool-house`, manifest row replaced, power 4350 W, mass 1155.8 t, 489 / 341 / 208 / 126 solids.
- Styles made again at 01:00 after the last publish (all five kits ended 0): `styles 6, renditions 5, scales 20, manifest rows 1, problems 0`.

## Style kits (T2/🧰️<style>/courtyard-pool-house.py)

All five follow the new house: openings of the four outer façades and the court, the glazed court front as one field, the hall, morning and dining sliders on their bones, morning terrace and its steps, roof stair, prop, gate and rail 3.36 m further south, datum −2.90, materials `render`, `frame`, `appliance`, `roof-gravel`; the two tiny windows beside the cantilever are gone.

## Opened

- 1:50, light solid: ground floor, cellar, roof plan, sections A to D, the four elevations (contact sheets); ground floor and east elevation once more after the dining slider grew to 2.6 m.
- 3D at 1:50 with material paint: eight sides, above and below, two cut views.
- Coarser: ground floor at 1:100 and 1:200, south elevation at 1:200, site plan at 1:500.
- The five styles at 1:100 (three drawings and three axonometrics each, `T2/🧰️goofy/look.ts --style <style>`).

## Remains

- Not reopened after the very last change: that change moved the north arrow of the roof plan and the site plan off the house to the top right of the plot chain; these two sheets were proved and checked but not looked at again. The 3D sheets show the dining slider 0.2 m narrower than published.
- `r3-sheet.ts --style` cannot draw this house (see `requests.md`); the styles were looked at with the goofy look tool instead, at 1:100 only.
- At 1:200 and 1:500 the room floors show the grey of the slab: these scales have no floor build-up.
- Depth by pen in the elevations works at 1:50 and 1:100 only (print check, see `requests.md`); at the coarser scales depth is tone alone.
- In the 3D sheet the render walls read mid grey in shade; the material is `render` #efece4 (viewer shading, not the model).
- The pool terrace is one paving solid of 0.8 m with its sub-base; the hobby room in the cellar has no daylight; the WC is ventilated by its shaft, which the plan shows as a crossed field without a note.
- `../assets/courtyard-pool-house/author-twin-cantilever-house.py` is a stray copy of another author's script (21:03); left untouched.

- 🛡️ Roof-stair glass over the landing now ends 60 mm above it (was 140-180 mm over a 2.6 m drop); thermal areas unchanged, mass +3 kg.
