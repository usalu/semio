# 🏠️ twin-cantilever-house — third pass

Source: `../assets/twin-cantilever-house/author-twin-cantilever-house.py` (the only source; `check-…sh fast|full|cli|gate`, `look-…sh`, `draw-all-…sh` beside it). At the start the script regenerated the published file byte for byte; the newer candidate JSON of the cut-off session was a stale intermediate and is gone.

## Own audit of the plans and the model (before)

| # | Defect | Kind |
|---|---|---|
| 1 | No material had a colour; at 1:100 the outer wall face was the insulation, at 1:200 and 1:500 concrete | A |
| 2 | Terrain: a 3 m block, lawn in 20 tiles, soil in three layers of tiles: seams across lawn and subsoil | C |
| 3 | South front: three unrelated sliding boxes, the swing on the axis of the dining door and in the way to the pool, the stair house a narrow box related to nothing | E |
| 4 | A loose larch cube ("pool technology") beside the pool | E |
| 5 | Roof terrace guard: under the two rising pipe arcs an open triangle up to 1.1 m high beside the walked terrace; glass and posts stood in one plane through each other | D1 |
| 6 | The door of the stair house was a fixed pane (a closed wall on the way to the roof) | D1 |
| 7 | Toilets on the door axis of the master bathroom and the family bathroom; no shaft anywhere; master bathroom above the open dining room without a way down for its drains | D6 |
| 8 | Lawn under the street cantilever, where nothing grows; the service door opened onto lawn; no splash strip along the walls | C |
| 9 | Beds as bare oak blocks, daybed without back | B8 |
| 10 | Drawings: north arrow small with N at an unclear end, two break lines in the stair, no handrail, room names 1.8 mm, 1.2 mm lettering at 1:200, levels as bold figures without mark, chains far from the house, section titles of 80 characters, elevations on a block of ground 3 m deep, partitions hatched, poché grey at 1:200 | B |
| 11 | Pool deck 4 cm above the lawn on sunk sleepers (two gravel levels), veranda joist ends open to the garden | sloppiness |

## What was redesigned

- **Garden front (E)**: one glazed band of 14 m (x 1.0 to 15.0, floor to +2.40) instead of three boxes; the two concrete wall lines that carry the bridge walls stand in it as two dark clad piers. The stair house is now 2.1 m wide and stands exactly over the west third of the loggia glazing (x 8.5 to 10.6), a glazed roof lobby with a real framed door. The swing hangs east of the door axis (x 5.4, z 11.4), swings towards the pool, in front of the fixed pane; the sliding panel of the dining room (x 7.5 to 10.6) and the way to the pool stay free. 2.0 m free ahead and behind, 1.4 m to the edge of the cantilever.
- **Street front (coordinator, step 2)**: the two children's windows are one ribbon (x 4.7 to 10.3) with a dark pier in front of the partition; bath window, front door and hall sidelight below take the same outer edges (4.7 and 10.3) and the same middle (7.8).
- **Pool**: the cube became a 2.2 m larch bench with the filter technology on the pool deck. Pool deck, stone coping and the veranda step are one level (+0.14): veranda +0.28 → deck +0.14 → lawn. Pool steps over the full east end.
- **Roof terrace (D1)**: the orange pipe is one curve: base plate with four bolts on the east parapet north of the terrace, up in a quarter arc, handrail along the east side, round the tip, back along the west side, down beside the stair house. Both arcs lie outside the walked terrace. Posts every 1.8 m, laminated glass between the posts, curved glass in the two corners, glass guard at the north end of the terrace and along the stair well inside the stair house. Gravel roof north (not walked, closed by the glass guard at the stair house), larch deck on the terrace.
- **Terrain (C)**: datum −2.25 (0.5 m below the pool slab). Soil, lawn (0.35 m topsoil), paving and gravel are one solid per connected surface with holes; the lawn island between path and drive is the only second lawn piece. Paved forecourt under the street cantilever with path, drive and service yard as one surface; 0.4 m gravel strip along all walls; gravel bed under the decks.
- **Plans (D6)**: two shafts (shower bath + family bathroom; master bathroom → dining corner, the kitchen opening moved to z 5.4 to 7.4 for it). Toilets beside the shafts and off every door axis; family bathroom door moved south, master bathroom door to the west end of the dressing room, one 3.9 m wardrobe. Beds with mattress and pillows, daybed with back.
- **Colour (A, G)**: every material has its palette colour; outer faces are render at every scale, copings aluminium, roof terraces pavers; every 2D shape of a solid names its material.
- **Drawing language (B)**: north arrow Ø 8 mm, needle with filled half, N at the tip, top right; names 2.5 / areas 1.8 / outdoor 2.2 mm, nothing below 1.8; level triangles in plans; stair with one break line, handrail, dot and arrow; ticks 1.5 mm, chains 10 mm from the upper bar and 7 mm apart (openings, partitions, steps, overall, on the north and east side); titles ≤ 28 characters; floor plans with the 3 m of surroundings filled with lawn (as the reference house); elevations with ground line and 0.4 m hatched strip, far faces in lighter pens and lower tones; partitions white, poché black at 1:200 and 1:500; furniture in the thinnest pen.

## Items of third-pass.md

| Item | Answer |
|---|---|
| A | all 26 materials coloured; no insulation or slab on an outer face: skin render at every scale, soffits render, a rendered reveal ring round every opening at 1:50 (checked painted from four sides and above) |
| B1–B12 | as listed above; B10 ground: heavy line, lawn edge, soil strip of 0.4 m with hatch at 1:50 and 1:100; B4 no chain on the south side (it would cross the veranda lettering) |
| C | datum, one solid per surface, path, forecourt, splash strip: done; no retaining wall on the plain site |
| D1 | street → sidewalk → path → forecourt → step → podium (+0.28) → door (+0.30) → hall → stair (walled) → hallway → second flight → stair house → framed door → terrace; living → band → veranda → step → lawn / pool deck → pool steps. Guards: loggia 1.10, terraces 1.05, roof terrace 1.10 (pipe) with glass down to the coping |
| D2 | layout openings = body openings (band: three fields in one skin opening); the upper storey has a room `stair` with its two tiny windows and a passage from the hallway (rule `house-model-wall`) |
| D3, D4 | floors and roofs under and over every room; pipe on bolted base plates on the parapet |
| D5 | swing as above |
| D6 | shafts, toilets, ventilation note in `provenance.notes` |
| D7 | garden front composed; street front unchanged (door, sidelight, pair of children's windows under one head) |
| D8 | 1:50 furniture is solid and plan from one table |
| E | band, stair house, swing, bench, terrain seams: done |

## Programme (net m²)

| Ground floor | m² | Upper floor | m² |
|---|---|---|---|
| Entrance hall | 15.83 | Hallway | 19.45 |
| Shower bath | 5.32 | Child 1 | 12.81 |
| Cloakroom | 5.58 | Child 2 | 12.81 |
| Pantry | 4.34 | Bathroom | 10.14 |
| Utility room | 6.84 | Study | 12.68 |
| Kitchen | 20.14 | Master bedroom | 26.04 |
| Dining | 24.80 | Dressing room | 8.33 |
| Living | 34.56 | Master bathroom | 10.53 |
| | | Stair | 5.06 |

Outside: loggia 9.92, roof terraces 25.92 + 33.12, veranda 66.60, pool deck 30.24, pool 43.20.

## Proof (final file, published 24 Dec 00:23)

- Step 1 published 22:43 after `r3-validate --volumes`: `VALID … schema 0, validateAsset 0, checkVolumes 0`.
- Step 2, full proof at 23:16: `VALID file/twin-cantilever-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`; check CLI `✓ twin-cantilever-house (1/1)`; published 23:31.
- After that full proof no solid changed: only the layout (room `stair`, its passage and two window openings, asked by the new rule `house-model-wall`) and 2D shapes of the drawings (ground strip with lawn edge, lawn fill of the floor plans, one screen rule).
- Final file: fast validator `VALID … schema 0, validateAsset 0`; validator with print checks `VALID file/twin-cantilever-house (file as it is): schema 0, validateAsset 0, checkVolumes not run (--volumes)`; silhouette gate `PASS` at 1:50 (h 0.0019), 1:100 (0.0150), 1:200 (0.0318), 1:500 (0.0938), IoU ≥ 0.999; `publish.ts`: manifest row replaced, powerW 3730.
- FULLAGAIN
- Styles made once more after that last publish (00:24): `check-styles-all.ts --asset twin-cantilever-house`: `styles 6, renditions 5, scales 20, manifest rows 1, problems 0`.

## Views opened

- 1:50, every drawing once on the final geometry: ground floor plan and upper floor plan (each as a full sheet, the ground floor also coloured), roof plan, sections A, B, C and the four elevations on contact sheets, the south elevation also coloured.
- 3D 1:50, painted with the material colours: eight sides (turn 0 to 315), from below, cut (near half removed), from above, on one sheet; four sides and above again after the reveals were added.
- Coarser scales: ground floor plan 1:100, upper floor plan 1:200, site plan 1:500.
- The five styles at 1:50 from the garden side on one sheet, manga also from the street.
- Not opened: enlarged crops of the plans (the crop of `draw.ts` ended the process twice on this loaded machine), sections and elevations at 1:100 to 1:500, the styles at coarser scales.

## What remains

- Lettering and line details were judged on full sheets and contact sheets only, not on enlargements; a collision of a small label with a line can have escaped.
- No dimension chain on the south side (two sides, north and east, carry the chains).
- The ground strip of the elevations and the cropped lawn of the plans end in a thin outline; the reference house masks that edge.
- The two rows of tiny windows leave out different axes (east 7 and 8 for the terrace door, west 6, 9 and 10): the doors sit where the rooms need them.
- The glass guards of the two lower roof terraces stand in the copings without a modelled shoe; the inner face of the parapets is fair-faced concrete.
- Styles: the five scripts were brought to the new house by changing their numbers (band, piers, street ribbon, stair house, pipe with its two feet, posts, bench, pool level, forecourt, swing place); their hand-drawn shadows, glints and texts were not redrawn, and the aquarell north elevation still paints the two children's windows without the pier.
- `check-volumes.ts --help` in the styles ticket starts a run over all assets instead of printing help; I started it by mistake and stopped it.
- 24 Dec correction: dining chairs (8) added to the 1:100 ground floor plan (already in layout, 1:50 plan and solids) and moved 0.13-0.15 m under the table. Fast validator VALID, chain PUBLISHED, styles check 0 problems.

- 🏷️ Room lettering at 1:50/1:100 clear of fittings, door swings, walls and section lines (shower bath, pantry, utility moved; cloakroom at 1.8 mm; stair lettering turned beside section A): `LETTERING_AT`, `STAIR_LETTERING_AT`.
