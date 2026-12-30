# 🏠️ stacked-box-house: rework

Author script: `../assets/stacked-box-house/author-stacked-box-house.py` (the only source; `🔣️.json` is generated).

## Defects found in the old house

Plan:

1. The stair was a free-standing straight flight in the middle of every storey; in the cellar it stood in the hobby room.
2. The laundry was the only way into the technical room.
3. The ground-floor kitchen had no window front of its own.
4. The stair landed on the middle floor in a leftover "gallery" of 31 m².
5. The bathroom door met the bedroom door.
6. The top storey was one stair hall with a study.
7. Rooms were rectangles in the frame of their box and were cut by the rotated box above or below; wedges between stair and walls were left over.
8. No arrival sequence: the entrance door opened into the living room, no wardrobe, no WC near the entrance.
9. No furniture, no door leaves, no handrail.

Modelling:

10. Every wall was cut into one prism per opening and per layer: seams across every façade.
11. Terrain was cut into many strips with seams across lawn and paving; the entrance path ended in the lawn; the heat pump stood on the path.
12. Railings were pipes without infill at their ends, the column pipe met the roof without plate.
13. The interior was empty at every scale.

Drawings:

14. Floor plans were tiny on the sheet (whole plot shown), terrain strip outlines ran across the sheet and through rooms.
15. The stair was a hatched block with an arrow; door arcs were 8-segment polylines without leaf.
16. The outline of the box above ran through the rooms.
17. Walls were drawn as many pieces with joints at every opening.
18. Small rooms carried numbers and a legend instead of their names.

19. Second critique round: the veranda had no outer edge in the plans; a wardrobe left a glass sliver of 0.196 mm in section A; the east and west elevations showed the seams of the terrain blocks below ground and a column footing over the terrain; the north elevation showed the loggia posts and the roof-terrace rail through the walls in front of them; the 1:500 site plan lost half the outline of the top box.
20. Proof round: the pipe column ended 20 mm short of the slabs it carries, the stair handrails floated 39 mm off their walls, a wall-hung basin stood 4 mm off its wall, the declared thermal areas no longer matched the model, and the 1:200 side view had see-through holes where a wall seen from behind was pierced and where a reveal was too narrow to draw.

## Design

Four boxes on a 15 % south slope, each turned against the one below (0°, 0°, 15°, 30°), one stair core through all four at the same place, wet rooms above one another on the shaft beside it.

- **Cellar (−2.90, garden level):** hobby room behind the sliding front to the veranda and pool; hall with stair, WC, laundry and technical room each reached from the hall; storage.
- **Ground (±0.00, entrance from the forecourt on the hill side):** entrance hall with wardrobe and WC, kitchen to the hill with its own window band and a door to the kitchen terrace, dining and living along the full glass front to the valley; the stair stands between hall and living.
- **Middle (+3.10, turned 15°, 5.0 m cantilever east):** child's room west, family bathroom and master bathroom on the shaft, corridor along the hill side with the five small windows, master bedroom in the cantilever with the loggia at its east end; door to the roof terrace on the ground box.
- **Top (+6.20, turned 30°, 4.1 m cantilever west):** study in the cantilever, shower room on the shaft, guest room east with the door to the roof terrace on the middle box.
- **Structure:** the long walls of the middle and top box are storey-high bridge walls (200 mm concrete, back span at least 1.5 times the cantilever) on the core and the walls below; the ground box cantilevers 3.0 m over the veranda on a 250 mm post-tensioned slab; the violet pipe column props the west cantilever from the ground-box roof slab to the top-box floor slab. No wall stands on an open room without one of these members (`facts.json`, cantilevers).
- **Stair:** two flights round a spine wall, 17/18/18 risers of 171/172/172 mm, going 280 mm, width 1.0 m, handrails on wall brackets.

### Programme

| Storey | Rooms (m²) | Sum |
| --- | --- | --- |
| Cellar | Hobby room 23.0, Storage 4.1, Cellar hall 13.6, WC 2.0, Laundry 8.1, Technical room 6.4 | 57.2 |
| Ground | Entrance hall 7.2, WC 2.1, Kitchen 17.7, Dining 26.2, Living 44.4 | 97.6 |
| Middle | Child's room 16.9, Corridor 19.0, Bathroom 4.5, Master bathroom 4.8, Master bedroom 19.4, Loggia 5.8 | 70.4 |
| Top | Study 23.8, Corridor 18.1, Shower room 5.9, Guest room 18.2 | 66.0 |

Gross floor area 413.1 m². Outdoors: veranda, pool 10 × 4 m, garden terrace, garden stair of 19 risers east of the house, kitchen terrace, forecourt, two roof terraces.

## What was changed

Plan: stair core in one place with landings; every room reached from hall or corridor; arrival sequence hall, wardrobe, WC; kitchen with its own daylight; middle and top storey divided into real rooms in the frame of their own box; furniture, sanitary fittings, door leaves with swing, handrails.

Modelling: one solid per wall side and layer with its openings cut in (no seams at openings or corners); terrain in few blocks, paths that lead somewhere, heat pump on its own slab; railings with glass and kerb, closed ends; pipe column vertical with base and head plate, bearing on the slabs; handrail brackets; veranda edge.

Drawings: floor plans cropped to the storey at 1:50 with dimension chains, room names and areas in the rooms, stair with steps, arrow and break line, door arcs; the box above only as its own outline where it projects; sections through the stair (A) and through pool, veranda and house (B) with level marks; elevations with one ground line, openings painted with their wall (no parts showing through a wall in front), rails sorted run by run; site plan with roof outlines.

Tools kept beside the author script: `print-check.ts` (print suitability of the three views and of every drawing of the set), `measure-areas.ts` (measured thermal areas and any volume measurement), `silhouette-dump.ts` (where body and drawing disagree).

## Proof

- Full proof (`r3-validate.ts --volumes`): `VALID file/stacked-box-house: schema 0, validateAsset 0, checkVolumes 0`; silhouette gate PASS at 1:50, 1:100, 1:200 and 1:500 (IoU at least 0.999 in every view); check CLI passed; published by `chain.sh` (`stacked-box-house PUBLISHED`).
- Last findings closed: the loggia railing runs to both walls, the sliding leaf is painted behind the end of its wall in the side views, the cut of section A follows the openings of an obliquely cut wall, and the thermal areas are stated from the model (`wall-west` 47.0 m², `railing-glass` 129.8 m²).

## Views opened

- Round 1: 1:50 plans of all four storeys (ground twice enlarged), sections, four elevations, 3D from 20°/110°/200°/290°.
- Round 2: 1:50 veranda crop, section A, section B, elevations south, east, north, west (before and after the fixes), roof plan, ground plan in German; 1:100 ground plan, section B; 1:200 middle plan, roof plan, south elevation; 1:500 site plan (before and after), south elevation; 3D from 65°/155°/245°/335°, from below at 110°/−20° and 290°/−15°, cut at 20° and 200°.
- Not opened: the remaining 1:100/1:200/1:500 sheets of the set (print-checked only).

## What remains

- Product convention: glazing is not filled in the light-line view, so far openings and interior show through glass in the elevations.
- From below, the terrain block hides most of the soffits in the 3D sheet; the soffits were judged in the two views where they show and in the sections.
- The corridors of the middle and top storey are long (19.0 and 18.1 m²) because each box is a 6 m deep bar with rooms at both ends; they carry sideboard and bench but no further use.
- The 1:500 site plan shows the rails of the roof terraces as double lines close to the roof edges.
- The cellar wall behind the filled kitchen terrace stands wholly in the ground and belongs to no thermal region (`BURIED`): it has no outer surface, so its heat loss to the ground is not modelled.
- `wall-west` measures 41.9 m² at 1:50 (the render skin alone) and 54.6 m² at 1:100 (insulation and concrete with their reveals); the stated 47.0 m² lies between both and inside both tolerances.

- 🏷️ Room lettering now keeps off furniture, door swings and section lines (a label may turn 90 degrees in its box where the room is narrow).
