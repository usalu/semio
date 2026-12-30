# 🏀 street-court-house: third pass

Scripts: `assets/street-court-house/` (`plan.py` every number, `model.py` solids, `drawings.py` drawing set, `kernel.py` projection, `author-street-court-house.py` document). `views.sh check | sheet <scale> | three <scale>` makes the validator run, the contact sheets of all drawings and the eight-side 3D sheet.

## Own audit (2026-12-23, candidate of 21:22: scripts and JSON agreed) and what was done

| # | Defect | Fix |
|---|---|---|
| 1 | 950 solids at 1:50, 304 of them net strands | 568: the net is a typified mesh on the bays of the arches (3 hoops per bay at 1:50, one set of chords repeated from bay to bay), pipes, base plates, bolts, tiny windows, veranda boards and joists are repeats of one solid |
| 2 | Windows of the three storeys of the long sides did not align | one 1.2 m module (the pitch of the tiny windows) for both long sides: large windows 2.4 m on the centres -7.1 and -2.3 over each other on all storeys, slots 0.8 m on 1.3 and 3.7, the tiny windows flank these axes; heads 2.30 m on every storey; garden front two bays of 3.0 m on both storeys; street front two bays of 2.6 m (garage door / glazed entrance, two windows above) |
| 3 | Outer stair to the court: concrete lump on a blade wall | steel stair: grating treads between flat stringers, landing on two posts, platform on the parapet, glass guards (also on the inner side of the lower flight: the drop was 1.5 m), cobalt handrails |
| 4 | Door living/kitchen beside the sideboard | open passage of 1.0 m at the hall end of the wall, sideboard shortened |
| 5 | Open nook under the upper flight on the ground floor (head height 1.5 to 2.9 m, no guard) | cupboard under the stair with wall and door |
| 6 | Hobby room 37.6 m² | bedroom 4 (14.8 m², west) and family room (20.2 m², east and street); the hall reaches both |
| 7 | Toilet of the guest wc in the axis of its door in the hall; toilets far from any shaft | wc entered from the entrance hall, leaf screens the toilet; two service shafts stacked through pantry, laundry and top shower room, toilets of bath, shower rooms and main bath on the shaft walls |
| 8 | Terrain: block of 2 m, six strips of lawn and gravel with seams, lower garden with two steps | plate to 0.5 m below the raft insulation; one solid each: soil (with the pit), lawn, gravel (veranda bed and 0.4 m splash strip along the west wall), side path, forecourt (ramp of 13 cm to the level threshold), street; the veranda lies one riser above the lawn |
| 9 | No material colours; insulation as the outer face at 1:100, concrete at 1:200 and 1:500; soffit insulation visible | every material has its colour of the family palette; the outer layer of every wall is the skin at every scale (white render below, larch boards on the top storey, larch soffit); roof terrace and roof strip pavers, court red EPDM with painted lines, sanitary ware ceramic, appliances grey |
| 10 | Elevations stood on a block of soil; glass showed the far facade through the house | ground line with a hatched strip of 0.4 m; panes are backed; faces that stand back get a thinner pen and a lower tone |
| 11 | North arrow an arrow; level a bare figure; chains with upright ticks and on one line; stair arrow pointing down on the upper floors; zigzag break | circle of 8 mm with needle, half filled, N at the tip; level triangle; three chains (openings, partitions, overall) 10 mm off and 7 mm apart with 45° ticks on two sides; one walking line from the dot at the lowest riser to the arrow at the highest; one diagonal break line |
| 12 | Plot rectangle as a frame round the ground floor and roof plan | ground cropped 1 m outside veranda, path and cantilever, edge masked: no frame line |
| 13 | Section A cut both flights across (floating bars); titles up to 35 characters | section A at z 3.5 through the half landings and the stair window; titles at most 24 characters |
| 14 | Lettering 3.5 / 2.5 / 1.5 mm mixed | room names 2.5 mm, areas, figures and levels 1.8 mm, outdoor names 2.2 mm |
| 15 | Partitions drawn like concrete | light partitions stay light with the heavy outline |
| 16 | Stair window missing in every plan | dashed in the ground floor plan (above the cut) |
| 17 | Base plates of the arches without bolts | four bolts per plate (1:50) |

| 18 | Coordinator, step 2: cobalt RAL 5013 reads black | pipes and handrails sky blue RAL 5015 (#2271b3) in material, pipes block, summary, tags, distinction |
| 19 | Coordinator: insulation showed round the loggia front and at the gate notch of the rear parapet | larch reveal lining in the loggia front; coping sill and jambs in the notch (1:50; at the coarser scales the skin is one layer) |
| 20 | Coordinator: lower storeys of the long sides still scattered | three formats only (large 2.4 m, ribbon 2.4 x 0.9 m, slot 0.8 x 0.9 m) on five axes that are the same on both storeys: east door/large, ribbon/ribbon, slot/slot, slot/slot, ribbon/large; west door-high/large, door-high/large, stair slot between the storeys, slot/slot, slot/slot, large/large. For this the guest wc and plant room moved (wc 3.6 m² between plant room and a larger entrance hall of 17.2 m²), store room and bedroom 4 on the first floor follow |
| 21 | Coordinator: 11 tiny windows per side in the model, 10 and 8 in the layout | all 22 are layout openings: the last of each row opens the loggia, the first two of the west row light the head of the stair, which is now a room of the top storey (7.0 m², passage from the hall) |
| 22 | Audit: north arrow read as pointing away from N; stair arrows "down" | the needle is a dart whose tip touches the N; the stair arrow stands at the highest riser and points up the stair (down the sheet where the upper flight runs that way): refuted |

## Programme (net, from the outlines; 400.5 m² without garage, terrace, loggia; circulation 17.6 %)

| Storey | Rooms (m²) |
|---|---|
| Ground | Entrance hall 17.2 with coats, bench and guest WC 3.6; hall 10.7; plant room 4.9; living 46.1, dining 17.0 and kitchen 15.1 as one garden wing; pantry 6.9 between kitchen and garage 23.3 |
| First | Bedrooms 20.8 / 20.7 / 13.2 / 16.7; bath 13.4; shower room 7.9; laundry 6.9; store 5.8; family room 20.2; hall 16.9 |
| Second | Main bedroom 37.4 behind the glass front with loggia 13.1, main bath 15.4, dressing 7.4; guest room 18.0; study 18.4; shower room 6.9; store 7.3; hall 18.7; stair 7.0; roof terrace 29.5 with the steel stair to the court |
| Roof | Roof deck with heat pump, court 15.0 x 8.2 m under seven sky-blue arches (CHS 114.3) and the net |

Walk: street, forecourt (ramp 13 cm), front door, hall, every room by a door or passage; sliders to the veranda, one riser to the lawn; stair to the top storey, terrace door, 18 risers of steel stair with guards on every open side, platform, gate notch in the parapet, 5 m of roof deck between glass railings, framed gate in the net. Every edge above 1.0 m has a guard of 1.0 m or more (terrace and roof railings 1.05 m, guards of the stairs 1.0 m above the nosing and reaching 0.1 m below it).

Not in the layout, by intent: the stair window (west, between ground and first floor) lights the half landing; its sill lies above the ground storey height, so the opening rule cannot hold it.

## Proof

At the final file (step 2, published twice: step 1 after the first proof, step 2 after this one):

- `r3-validate --volumes`: `VALID file/street-court-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`
- Silhouette gate: `1:500 … PASS`, `1:200 … PASS`, `1:100 … PASS`, `1:50 self-weight limit 0.015 … elevation iou 1.000 h 0.0112 | front iou 1.000 h 0.0019 | plan iou 1.000 h 0.0000 PASS`
- Check CLI: `✓ street-court-house (1/1)`
- Published: `published street-court-house … manifest row replaced; collection single-family-houses has 8 assets`
- Styles, made after the last publish (scripts `🧰️<style>/street-court-house.py` updated to the new openings, materials, terrain and stair): `styles 6, renditions 5, scales 20, manifest rows 1, problems 0`
- Solids: 573 / 325 / 175 / 110 at 1:50 / 1:100 / 1:200 / 1:500 (was 950 / 470 / 247 / 146).

Opened after the last change: all four plans, three sections and four elevations at 1:50 (solid view, English) as two contact sheets; the 3D model at 1:50 in material paint from eight sides and from below as one sheet, and the cut sheet; plans at 1:100, 1:200 and 1:500; the five styles at 1:100 as one sheet.

## Remains

- ~~At 1:100 the names of four small rooms touch a furniture symbol (top shower room, dressing room, store room, family room); at 1:200 the number 201 of the roof terrace lies on section line A. The label positions are hand-set per room and were tuned for 1:50.~~
- 1:200 plans carry the overall chains only (openings and partitions from 1:100 down).
- The stair window is the one pane without a layout opening (see above).
- The halls of the upper floors stay 11.6 m and 12.8 m long (1.46 m wide): the price of rooms on both long sides of a 9 m deep house.
- Not opened after the last change: the line view, the German sheets, sections and elevations at the coarser scales (they were generated and pass the print check).
- The style scripts were brought up to the new house by replacing coordinates, materials and terrain; aquarell and futuristic keep their own palette and their texts still call the top storey dark.
- In the shaded 3D views of the viewer the white render reads grey on the sides away from the light; the material is #efece4.
- `court` in the building block still says 15 x 9 m (outer faces); the playable floor is 15.0 x 8.2 m.
- 24 Dec correction: stair window declared as `window-stair` (ground) and `window-stair-2` (first floor), with room `stair` on both floors; ground-floor entry is the cupboard door (now 0.8 m) declared as a layout opening. Fast validator VALID, chain PUBLISHED, styles check 0 problems.
- 24 Dec labels: lettering moved per scale (`LETTERING_AT` in `drawings.py`: store, family, shower, dressing; terrace number off section line A at 1:200/1:500). VALID, chain PUBLISHED, styles 0 problems, label audit clean.
