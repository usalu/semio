# 🏛️ Third Pass: Finish All Eight Houses and Their Display (2026-12-23, 21:35)

The dev's verdict on the second pass: "modeled completely sloppy with a lot of logical errors and the display is poor. Handcraft everything perfectly like an architect."

The second wave was cut off at 21:23 by an app restart. Its state is good and is the base: continue it, do not start over. `brief.md` (paths `R S K P T`, layout rules, tools, method) stays binding; this file adds to it and wins where they differ. Everything runs through `sh P/run.sh`.

## A. Colour (new: `materials[].colour`, `materials[].opacity`)

`Material` has `colour` (`#rrggbb`, lower case) and `opacity` (0..1]. The solid views, the 3D view and the exports paint it. EVERY material of a house gets a colour. The family palette (same meaning, same value in every house):

| material (ids of the houses) | colour | opacity |
|---|---|---|
| fair-faced concrete (concrete) | #b9b7b0 | |
| white render, cladding (render, insulated-render, cladding) | #efece4 | |
| insulation (insulation, mineral-wool, xps, roof-insulation where hidden) | #e6d28a | |
| partitions, plaster, gypsum, drywall, masonry | #ebe8e1 | |
| screed and floor finish (screed, finish) | #c9b694 | |
| roof gravel, roof build-up seen from above (roof-gravel, roofing, roof-finish, roof-insulation) | #a9a79f | |
| pavers, paving | #c4c0b6 | |
| natural stone coping (stone) | #d3ccbd | |
| oak, furniture, joinery, fitout, doors of oak | #b88a5b | |
| white door leaf | #f1efe9 | |
| larch, timber | #c08a56 | |
| window glass (glass, triple-glazing) | #9fc3cc | 0.35 |
| safety glass, railings (safety-glass, rail-glass) | #b5d6d8 | 0.25 |
| window frames, anthracite (frame) | #3a3f43 | |
| aluminium, copings (aluminium, coping) | #a7abad | |
| galvanised steel (steel) | #8d9296 | |
| white steel | #f2f2ee | |
| casings of heat pumps (unit, unit-steel, casing, appliance, steel-grey) | #6f767b | |
| ceramic | #f7f7f4 | |
| net | #2f3437 | 0.9 |
| rope | #c9b98f | |
| pool water | #4fa9bf | 0.75 |
| lawn | #7f9f5a | |
| artificial turf | #4f8a4a | |
| sports floor, green / court surface EPDM | #4c8f74 / #b5563f | |
| line paint | #ffffff | |
| gravel | #bdb5a4 | |
| soil | #8a7560 | |
| asphalt | #55585b | |
| turquoise RAL 5018 / telemagenta RAL 4010 / traffic yellow RAL 1023 / emerald RAL 6001 | #058b8c / #bc4077 / #f0ca00 / #366735 | |
| signal red RAL 3001 / signal violet RAL 4008 / pure orange RAL 2004 | #9b2423 / #844c82 / #e75b12 | |

The visible outer face of a wall must be the material one sees (render, not insulation; coping, not raw slab). Where 3D shows insulation or a slab layer on an outer face at any scale, that is a defect.

## B. One drawing language for all houses

Same symbol, same paper size, in every house and at every scale (paper mm; the generator of each house writes them):

1. **North arrow**: circle Ø 8 mm, one needle through the centre, filled half, the letter "N" outside the circle AT THE TIP of the needle. Top right of the sheet. It points north in all plans of the house.
2. **Lettering**: room name 2.5 mm, area 1.8 mm directly below, both horizontal on the sheet (in turned storeys along the walls); terrace and garden names 2.2 mm; dimension figures 1.8 mm; levels 1.8 mm. Nothing smaller than 1.8 mm, no label over a line, furniture or section line.
3. **Poché**: cut load-bearing walls and slabs carry the concrete hatch, insulation the cross hatch, partitions stay white with cut outline, the outline of the cut is the heaviest pen of the sheet and closes at every corner. At 1:200 and 1:500 the wall is solid black.
4. **Dimensions**: 45° ticks 1.5 mm, chains 7 mm apart, first chain 10 mm from the outermost element; openings, then partitions, then overall; on two sides at least; no chain through a terrace label.
5. **Levels**: triangle with figure, ±0.00 at the ground floor. Two marks closer than 3 mm are spread with a leader.
6. **Stairs**: treads, walking line from a dot at the lowest riser to an arrow at the highest, always pointing UP, "up" / "auf" at the dot; one diagonal break line; the flight above the cut dashed; handrail.
7. **Doors** quarter arc with leaf; sliding panels with their arrow; windows with frame, pane and sill line.
8. **Furniture** in the thinnest pen, always complete: table with chairs, bed with pillows, sofa with back.
9. **Sheet**: the floor plan fills the sheet; surroundings at most 3 m, cropped with no frame line around the ground (no rectangle of the plot in a floor plan).
10. **Elevations**: no massive block below ground. The ground is one heavy line that follows the real terrain with a hatched strip of 0.4 m below it; cellar, plinth and pool below ground dashed or absent. Depth shows in the pens: near outline heavy, far thin. Glass is glazing, not a hole: the reveal, frame and a pane that hides the interior.
11. **Sections**: ground cut with the soil hatch, 1.0 m below the lowest foundation at most; furniture beyond in the thin pen.
12. **Titles** at most 28 characters in both languages ("Section A-A", "Schnitt A-A", "South elevation (garden)"). The long explanation goes to the report.

## C. Terrain

- The flat datum lies 0.5 m below the lowest foundation or excavation (not deeper; `design.md` said ≥ 1 m: changed). A house without cellar gets a slim site plate, not a 3 m block.
- Lawn, gravel, paving and asphalt are each ONE solid per connected surface (use holes; split only where a level or slope really changes). No seam line across a lawn, a path or the subsoil.
- The site is a garden: path to the entrance, terrace, gravel edge along the walls (0.4 m splash strip), a retaining wall that starts and ends in the ground.

## D. Logic an architect checks (every one, every house)

1. A person walks in 3D: street → path → steps → door → every room → terrace → garden → pool, → roof court. No drop, no missing riser, no closed wall, no missing opening in guard or net. Every drop of more than 1.0 m has a guard of ≥ 1.0 m (the lower edge gap ≤ 0.12 m).
2. Each opening of the layout is a real opening in the body at 1:50 and 1:100, in the plan and in the elevation, same place, same size, same count; and the other way round.
3. Every room has a floor under it and a ceiling or roof above it.
4. Every wall, column and pipe ends on something: foundation, slab, beam, head plate. Pipe feet: a flat base plate with four bolts on a concrete footing whose top is flush with the ground. No bulbs, barrels, leaning cylinders.
5. A swing never hangs in front of a door or in a path: 0.6 m clear to walls and railings, 2.0 m free ahead and behind.
6. Wet rooms on shafts, no toilet seen from the open door of the hall, no bed head under a window with a sill below 0.9 m unless deliberate, no bathroom without ventilation note.
7. Composition: every façade is composed. Window heads align, axes align between storeys, tiny windows keep one rhythm, the glazed front is the face of the house. No blind façade towards garden or street, no lonely leftovers.
8. Furniture exists in 3D exactly where the plan shows it at 1:50.

## E. Per house

Finish first what the second wave left in work (candidates newer than the catalog). Read your audits `audit-<slug>-*.md` and settle every high and medium finding, by a fix or by a measured refutation in your report.

- **corner-football-house**: published. North arrow far too big; upper plan: child's rooms door swing into the corridor (turn them inward); hall 22.8 m² and gallery 25.5 m² need a use or go smaller; long façades have 0.4 m windows only: give the south façade (garden, dining, living, master) composed large openings beside the rows, so the house opens to its garden; report placeholders `RENDITIONS`, `REMAINS`.
- **courtyard-pool-house**: candidate newer than catalog. Balcony stair starts above the lawn (footing block 0.87 m): begin on grade or on the deck; guard gap 0.28 m; hall 27.4 m²; mass 7410 t is far too high (terrain counted?): check, others are 600 to 1300 t; roof balcony must be reached from the house, not only from the lawn. The south front of the bar and the north wall look closed: compose.
- **garden-veranda-house**: script newer than JSON. The veranda floats 0.9 m on thin stumps over bare ground: solid substructure, a guard or a continuous seating step on the open edge, planting or gravel below; the street façade; the roof terrace railing dark and heavy; the pipe reads as a stray hook: give it one generous curve that visibly carries tip and handrail. Report is unfinished.
- **hillside-badminton-house**: 1:50 topsoil seen from below is a paper-thin sheet over a black gap: close the terrain. Seams between the storeys of one façade. Street/valley front: garage and entrance composed with the tower. The arch tunnel is taller than the house storeys: check the 6 m clear height is needed and lower or refine it.
- **slope-cantilever-house**: candidate newer than catalog. The pipe stands on a barrel: base plate on a footing flush with the slope, pipe one generous curve (not a nearly straight stick); garden steps end free on the slope: lead them to a path or landing with handrail; retaining walls end free at the plot edge: run them out into the slope; terrain is a huge wedge: datum rule C.
- **stacked-box-house**: candidate newer than catalog. North arrow has its N at the tail; label "Master bathroom" on the section line; corridors 19 and 18 m²; top storey façade windows scattered: align; garden side excavation walls end in knife edges in the slope: retaining walls with real thickness; report placeholders `PROOF_LINES`, `RENDITION_REMAINS`.
- **street-court-house**: candidate newer than catalog. 950 solids: too fine, look for texture instead of strands; three storeys of windows in the long façades do not align with each other: compose; the outer stair to the court climbs as a dark lump at the rear: make it a light, legible flight; door from living to kitchen blocks the shelf; the living room stair opening without guard; hobby room of 37.6 m² is filler: make it a family room or a fourth bedroom.
- **twin-cantilever-house**: candidate newer than catalog. South façade is dull and symmetric: glazed fronts, swing hanging before the dining door, a lonely stair tower without relation; compose it (stair house glazed and in line with an axis, swing beside the glazing, one long opening instead of three boxes). A loose cube on the pool edge: remove or make it the bench. Terrain seams.

## F. Done means

1. Every item of A to E answered in `P/<slug>.md`; no placeholder left.
2. Full proof `VALID`, silhouette gate `PASS`, check CLI `✓`, at the final file; published; the five styles made again after the last publish with `check-styles-all.ts --asset <slug>` at 0 problems, and each style looked at.
3. You opened, after the last change: all plans at 1:50, all sections and elevations at 1:50, 3D from eight sides, above, below, cut; one sheet per coarser scale.
4. PNG and logs of the house deleted, scripts and reports kept.

## G. From the 2D depiction agent: how drawings get colour (read now)

No schema change: a 2D shape is coloured through its existing `material` field (the id of a `materials[]` entry with a `colour`). A shape without `material` stays grey by `tone`. So in the generator of your house:

1. Every filled shape of every view, drawing (plans, sections, elevations, site and roof plan) and volume solid that shows something real has a `material`: ground, paths, drives, terraces (`lawn`, `paving`, `gravel`, `asphalt`, `soil`), pool water (`water`), furniture and fixtures (`oak`/`fitout`/`ceramic`), door leaves, rails, pipes, window panes (the glazing material, role `glazing`).
2. Without `material`: only what is drawing convention (north arrow, level marks, dimension and leader symbols, swing arcs, voids, contour lines).
3. A dark window "void" in an elevation is glass: give it the glass material (not black, not none).
4. Cut elements (`cut: true`) need no special colour: the depiction darkens the material colour itself. Keep `material` and `hatch` on them.

## H. 3D sheet: material paint and style renditions (ready)

`T/r3-sheet.ts` (run as usual through `sh P/run.sh <bun> T/r3-sheet.ts …`):

- `--paint material` paints every solid with `materials[].colour` and `opacity` (glass and water see-through); a material without colour keeps the grey-mauve role tone, so a mauve solid in this picture is a missing colour. Flush solids of one material show no seam line.
- `--style <style>` draws the styled body of `<asset folder>/🎭️styles/<style>/🔣️.json` in its swatch colours; `--style <path to a rendition .json>` draws that file (then `<category>/<slug>` may be left out, or give `--file <asset .json>` to use a candidate's rig). Both work with `--only`, `--scale`, `--cut`, `--turn/--tilt`.

Example: `r3-sheet.ts houses/<slug> --file <candidate.json> --scale 100 --paint material --no-rig` and `r3-sheet.ts houses/<slug> --scale 100 --style manga --no-rig`.

## H. Pace (dev's order, 22:05): finished work early, little usage

The weekly usage limit already stopped this wave once with nothing published. From now on:

1. **Publish in steps.** Step 1: material colours (table A, section G), the high findings, logic errors of section D, terrain C → prove → publish. Step 2: drawing language B and composition E → prove → publish. The five styles are made ONCE, after step 2. After every step the catalog holds a better, valid house; never leave a script half-edited at the end of a step.
2. **Two rounds at most** of looking and correcting per step. Fix what an architect would object to; do not chase 0.1 mm.
3. **Look economically.** Contact sheets (`contact.ts`) instead of single pictures; open an enlarged crop only to settle a doubt. No repeated full reads of files; read ranges. Pipe tool output through `tail`. This replaces F.3: open every plan, section and elevation at 1:50 once after the last change, the 3D model as one eight-side sheet and one cut.
4. The full proof runs once per step, the fast validator in between.
5. Reports are short: defects → fix, programme, proof lines, what remains.

## H. 2D drawings: what `material` and `tone` do in a coloured house (addition to the first section G, read now)

A 2D shape names its material in its field `material` (= `materials[].id`), e.g. `{ "kind": "rect", …, "material": "render", "tone": 0.93 }`. With a `colour` on that material the solid views paint it, without any other field.

- Elevations: depth is tonal. Of the shapes of one material the lightest `tone` is painted in the material colour; a lower `tone` is darkened. So give a face that steps back a lower tone, and two faces in one plane the same tone.
- Body and ground shapes with the same `material`, `region`, `tone`, `hatch` show no line between each other (soil, lawn, paving whatever their tone). A line you expect between two storeys or two boxes at different depth needs a different tone.
- Plans and sections: `cut: true` is painted dark, everything else paler; tone plays no role there.

## I. Reference for the graphics: street-court-house (coordinator, 23:15)

All eight houses must look like sheets of ONE set in the site (view "light solid"). The published `street-court-house` is the reference; read how `../assets/street-court-house/drawings.py` does it and match it:

- Floor plans: every room has a filled floor (`screed`/`finish`; bathrooms and WC the same), terraces and decks `larch` or `paving`, the 3 m of surroundings filled with `lawn`, paths `paving`, street `asphalt`, pool `water`.
- Elevations: glass in the light glazing colour with its frame (not near-black), the ground as a filled strip in `soil` with hatch and a thin `lawn` edge, pool deck and terrace visible in front.
- Sections: poché dark, rooms beyond pale, soil filled and hatched, storey names at the plan cut marks, levels on one side, dimension chains on the other.
- North arrow, lettering, ticks and levels as in section B.
- **Styles:** nets are never drawn as a closed surface in any style (pipes and lines only, gables too), and each style follows the present material of a storey (larch reads warm, render light), also in its texts.

## J. Tool queue (coordinator, 00:05)

- Full proofs (`--volumes`) now run one after another through `run.sh` (they were killed by the memory guard when several ran at once). Just start them and wait; do not start a second one.
- Commands of `repo` itself (`repo typecheck`, `repo test-file`) go WITHOUT `run.sh`: they have their own queue and only block a slot.
- Use the fast validator for everything but the last proof.
