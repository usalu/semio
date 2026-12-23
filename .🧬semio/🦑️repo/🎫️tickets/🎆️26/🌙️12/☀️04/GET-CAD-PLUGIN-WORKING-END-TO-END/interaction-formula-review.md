# Interaction formula review

Independent check of the figures the CAD interactions show. Script: `interaction-formula-review.py` (`python3 -I`), expected values are computed in the script from geometry and building rules, shown values come from `simulate-interaction.py`. State of the tool files: 2026-12-22 16:11; other workers were editing them during the review.

Result: 412 comparisons in 42 tools, 380 pass, 32 fail.

Base of the JSON paths: `modelDefinitions/`. Paths use the form `/section/index(name)`.

## Confirmed errors, ranked

| # | Severity | Tool and JSON path | Case | Expected | Shown | Suggested fix |
|---|---|---|---|---|---|---|
| 1 | High | constructOneWayRe `/display/states/4/items/14(info)/rows/11(moment)` | cantilever, l = 4 m, h = 0.25 m | q l²/2 = 107.7 kNm | 26.9 kNm (q l²/8, a quarter) | moment coefficient per support condition (cantilever 1/2), rename the row accordingly |
| 2 | High | placeConcreteWall `/definitions/25(concreteVolume)`, `/definitions/26(formworkArea)`, weight row | closed 4 x 3, t 0.3, line on a face | 10.56 or 12.54 m³; 70.4 or 83.6 m² | 11.55 m³; 77.0 m² (±9 %) | compute from the justified centre line: L = axis length ± 4 t for a closed outline (miter offset), mitre the placed boxes |
| 3 | High | placeWall `/display/states/2/items/4(facts)/rows/3(volume)` | closed 4 x 3, t 0.3, line on a face | 13.68 or 11.52 m³ | 12.60 m³ (-8 %, +9 %); boxes leave notches outside or overlap inside at the corners | same as 2. Also: "left" means the opposite side in placeWall and placeConcreteWall |
| 4 | High | extrudeCrv `/display/states/1/items/7(readout)/rows/2(area)` | 4 m line, direction along the line, and at 45 degrees | 0 m²; 8.00 m² at d = 2.83 | 16.0 m²; 11.31 m² (+41 %) | length x distance x sin(angle between direction and line); refuse a parallel direction |
| 5 | Medium | extrudeWire `/display/states/1/items/11(readout)/rows/3(volume)` | upright 4 x 3 profile, direction +Z, d = 2 | 0 m³ (swept in its own plane) | 24 m³ | area x distance x abs(cos(direction, profile normal)), or extrude along the normal |
| 6 | Medium | placeBeam `/definitions/32(undersideHeight)`, rows `headroom` | beam top clicked at z = 6, depth 0.5 (upper storey) | height above that storey's floor, e.g. 2.5 m | 5.5 m, tone good | measure from the active level, or rename to "underside level" |
| 7 | Medium | placeCeiling `/definitions/35(borderPanelLength)`, `/definitions/44(borderPanelWidth)`, `/display/states/1/items/16(readout)/rows/9(border-x)`, `rows/10(border-y)` | 3.6 x 2.4 room (exact fit); 4.85 m side, corner alignment | 0.600 m; 0.050 m sliver (warning) | 0.000 m, tone good (also 2e-16 rounding remainder) | a zero or near-zero remainder is a full module; report the smaller of both border panels |
| 8 | Medium | fillet `/guards/8(sizeFits)` | 30 degree corner, legs 4 m, empty value | rejected or default clamped to the shown limit 1.07 m | accepted although the announced default "half the shorter curve" is 2.0 m | default = min(half shorter, largestRadius), or include the default in the guard |
| 9 | Medium | arc, angle annotation (`/display/states/4`) | clockwise drag, counter-clockwise sweep 270 | 270 degrees | annotation 90, readout 270 and length 2πr·3/4 | angle annotations are unsigned (`angle_between` / `angleBetween`): give the display item a directed sweep |
| 10 | Medium | placeRailing `/definitions/74(shownPanelArea)`, `/definitions/77(placedPanelArea)` | panel infill, 3 m at 1.5; 9.3 m at 1.0 | 2.145; 6.45 m² (the placed panels) | 2.25; 6.975 m² (+5 to +8 %) | subtract 0.07 m per bay, or sum the panel parts |
| 11 | Medium | polyline `/display/states/1/items/8(info)/rows/5(area)` | vertical triangle 3 x 4 | 6 m² | 0.00 m² | `polygonArea` projects to XY (TS `polygonMeasures`, Rust `plan_area`): use the 3D Newell area, as selection records already do |
| 12 | Medium | box `/machine/states/13(first_corner_height)/on/0(pointer.move)` | pointer dragged 2.5 m; -2 m | h = 2.5; 2.0; V = 30.0 | 2.51; 2.01; V = 30.12, 30.15, committed too (+10 % for a 0.1 m plate) | remove the `+ 0.01` on abs(z1 - z0); clamp with max() if a minimum is needed |
| 13 | Low | placeSlab `/definitions/17(slabLength)`, `/definitions/18(slabWidth)` | 3 points, second point 3 m higher | plan 4 x 3 | 5.0 x 2.4 | measure in plan (project points to the slab level) |
| 14 | Low | constructReinforc-c38891 `/display/states/3/items/13(info)/rows/8(insulation)` | any | "Insulation thickness (λ = 0.035)" in m | label "Insulation λ = 0.035 W/(mK)" above a value of 0.160 m | rename the row |
| 15 | Low | placeMushroomColumn `/display/states/1/items/6(values)` and `/display/states/0/items/4` | square shaft and capital | side lengths | "Ø 0.40 m → 1.20 m" (diameter sign) | use "□" or "a =" |
| 16 | Low | placeWindow `rows/3(head)` | German | "Höhe Sturzunterkante" or "Sturzunterkante" | "Sturzhöhe" (means the depth of the lintel) | rename |
| 17 | Low | copy `/display/states/2/items/15(readout)/rows/6(reach)` | German | "Reichweite gesamt" | "Gesamtlänge" | rename |

Found during the review and fixed by another worker before it ended (16:09 to 16:10): horizontal surface picks of a rectangle turned 30 degrees used the axis-aligned box (10 x 4 m reported as 90.2 m², span 8.46 m instead of 4 m) in constructHull, constructRoof, constructBasePlate, constructOneWayRe, constructSolidEle and constructSurfaceE. All six now refuse such a pick. Remaining: the refusal shows no message, the prompt just stays.

## Matters of judgement

- Ceiling plenum is storey height (3.0 default, not typeable) minus clear height minus 0.04, with no floor slab or build-up. If "Geschosshöhe" means floor to floor, 0.46 m "good" is about 0.2 to 0.35 m too much.
- Base plate: H_T = U·A and peak at ΔT 30 K against ground; B' is shown but unused. Ground losses are overstated (the notes state that no ISO 13370 reduction is applied; the readout does not).
- Windows: g·A without frame factor, so the solar aperture is about 30 to 40 % high.
- Gable roof names one slope azimuth although half of the area faces the opposite way.
- External wall: outward defaults to the right of the drawing direction, so a clockwise outline reports inward azimuths until `r` is pressed.
- Reinforcement mass is main or vertical bars only (no transverse bars, links, laps), ratio is taken on b·h (minimum reinforcement is defined on b·d). "Steel mass" reads as the total.
- constructReinforc-c38891 asks for a ratio but shows no steel area or mass although `steelMass` is defined.
- Column slenderness bands differ: placeColumn "good" up to 70, constructReinforc-411bd6 "neutral" above 25. Mushroom column slenderness uses the shaft below the capital only.
- Window sill tone turns good at 0.80 m; Swiss SIA 358 practice asks 1.0 m of parapet, Austrian OIB 4 0.85 m (with upper floors).
- Door clear width = opening - 0.12; the default 1.01 m door (0.89) is rated below the 0.90 m barrier-free width.
- Stair: a step rule of 0.693 is toned "error" though it is a comfort band; very long goings and low risers stay "good".
- Box and cylinder: dragging downwards shows a positive height and builds upwards.
- Box readouts go negative (volume -30, surface -2) if a negative `set.height` arrives; the stepper minimum 0 prevents this in the UI and commit is blocked.
- Line element with two pinned ends is not flagged, although with 6 DOF per node it keeps a torsional rigid-body mode unless "pinned" restrains torsion.
- Polyline: a self-intersecting outline shows area 0 without a warning; the row "Segment angle" (heading from +X) and the angle annotation (between segments) show different values.
- Rotate: annotation shows 90 where the label says -90.
- Railing "Post spacing here" and "gap" describe one segment only.
- German: "Plattenfläche" for a railing infill (better "Füllungsfläche"); "ß" and "ss" spellings are mixed across tools.
- The simulator's `selection_record` measures wire and surface area in XY only; the runtime uses the 3D area. Simulator runs therefore show 0 m² for upright profiles in extrudeWire and offsetSurface, which the app would not.

## Not checked

- The running app and renderer (figures come from the simulator; angle and polygon-area behaviour was confirmed by reading the TypeScript and Rust sources).
- Kernel geometry of committed results, and the ghost geometry of transforms beyond box volumes.
- Tools without derived figures or outside the list: move, length, area, volume, booleans, split, trim, join, explode, loft, sweeps, curve and surface constructors, line, plane, anchor.
- Some entry variants: box diagonal, three-point, vertical and cube modes, circle diameter mode, typed arc angles (they commit at once), curve picks of most building tools, the column-section face pick.
- Tone thresholds were judged from readouts of the tried cases only, not at every boundary.

## Figure by figure

| Tool | Figure | Cases | Example case | Expected | Shown | Verdict |
|---|---|---|---|---|---|---|
| placeWall | volume (mitred ring) | 6 | closed 4x3 t0.3 just1 order1 | 13.68 | 12.6 | FAIL 4/6 |
| placeConcreteWall | volume (mitred ring) | 6 | closed 4x3 t0.3 just1 order1 | 10.56 | 11.55 | FAIL 4/6 |
| placeConcreteWall | formwork (both faces) | 6 | closed 4x3 t0.3 just1 order1 | 70.4 | 77 | FAIL 4/6 |
| placeConcreteWall | volume | 2 | single 5 t0.3 | 4.125 | 4.125 | PASS |
| placeConcreteWall | formwork | 2 | single 5 t0.3 | 29.15 | 29.15 | PASS |
| placeConcreteWall | weight | 2 | single 5 t0.3 | 10.31 | 10.31 | PASS |
| placeConcreteWall | slenderness | 2 | single 5 t0.3 | 9.167 | 9.167 | PASS |
| placeRailing | total | 2 | L=3.0 s=1.5 | 3 | 3 | PASS |
| placeRailing | posts | 2 | L=3.0 s=1.5 | 3 | 3 | PASS |
| placeRailing | panel area = built panels | 2 | L=3.0 s=1.5 | 2.145 | 2.25 | FAIL 2/2 |
| placeCeiling | area | 3 | (4.85, 3.0) corner | 14.55 | 14.55 | PASS |
| placeCeiling | trim | 3 | (4.85, 3.0) corner | 15.7 | 15.7 | PASS |
| placeCeiling | border-x | 3 | (4.85, 3.0) corner | 0.05 | 0 | FAIL 2/3 |
| placeDoor | width | 2 | wall 5 yaw 0.00 | 1.01 | 1.01 | PASS |
| placeDoor | clear | 2 | wall 5 yaw 0.00 | 0.89 | 0.89 | PASS |
| placeDoor | height | 2 | wall 5 yaw 0.00 | 2.135 | 2.135 | PASS |
| placeDoor | lintel | 2 | wall 5 yaw 0.00 | 0.615 | 0.615 | PASS |
| placeDoor | wall | 2 | wall 5 yaw 0.00 | 5 | 5 | PASS |
| placeWindow | width | 2 | wall 5 yaw 0.00 | 1.2 | 1.2 | PASS |
| placeWindow | height | 2 | wall 5 yaw 0.00 | 1.25 | 1.25 | PASS |
| placeWindow | sill | 2 | wall 5 yaw 0.00 | 0.9 | 0.9 | PASS |
| placeWindow | head | 2 | wall 5 yaw 0.00 | 2.15 | 2.15 | PASS |
| placeWindow | ratio | 2 | wall 5 yaw 0.00 | 0.1091 | 0.1091 | PASS |
| placeWindow | wall | 2 | wall 5 yaw 0.00 | 5 | 5 | PASS |
| placeBeam | span | 2 | span 6.0 | 6 | 6 | PASS |
| placeBeam | ratio | 2 | span 6.0 | 12 | 12 | PASS |
| placeBeam | volume | 2 | span 6.0 | 0.9 | 0.9 | PASS |
| placeBeam | mass | 2 | span 6.0 | 2250 | 2250 | PASS |
| placeBeam | headroom | 2 | span 6.0 | 2.5 | 2.5 | PASS |
| placeSlab | area | 2 | rotated 4x3 | 12 | 12 | PASS |
| placeSlab | perimeter | 1 | rotated 4x3 | 14 | 14 | PASS |
| placeSlab | volume | 1 | rotated 4x3 | 2.4 | 2.4 | PASS |
| placeSlab | weight | 1 | rotated 4x3 | 6 | 6 | PASS |
| placeSlab | slenderness | 1 | rotated 4x3 | 15 | 15 | PASS |
| placeSlab | dim:length | 1 | second edge point 3 m higher | 4 | 5 | FAIL 1/1 |
| placeSlab | dim:width | 1 | second edge point 3 m higher | 3 | 2.4 | FAIL 1/1 |
| placeRoof | plan | 2 | gable (10, 6) | 77 | 77 | PASS |
| placeRoof | area | 2 | gable (10, 6) | 100.5 | 100.5 | PASS |
| placeRoof | volume | 2 | gable (10, 6) | 19.25 | 19.25 | PASS |
| placeRoof | ridge | 2 | gable (10, 6) | 5.767 | 5.767 | PASS |
| placeRoof | eave-edge | 2 | gable (10, 6) | 2.58 | 2.58 | PASS |
| placeStair | steps | 3 | rise 2.8 half=False | 16 | 16 | PASS |
| placeStair | riser | 3 | rise 2.8 half=False | 0.175 | 0.175 | PASS |
| placeStair | going | 3 | rise 2.8 half=False | 0.28 | 0.28 | PASS |
| placeStair | rule | 3 | rise 2.8 half=False | 0.63 | 0.63 | PASS |
| placeStair | ang:pitch | 3 | rise 2.8 half=False | 32.01 | 32.01 | PASS |
| placeColumn | volume | 2 | 0.3x0.5x4.0 | 0.6 | 0.6 | PASS |
| placeColumn | section | 2 | 0.3x0.5x4.0 | 0.15 | 0.15 | PASS |
| placeColumn | slenderness | 2 | 0.3x0.5x4.0 | 46.19 | 46.19 | PASS |
| placeMushroomColumn | volume | 2 | shaft 0.4 ratio 3.0 | 0.876 | 0.876 | PASS |
| placeMushroomColumn | capital | 2 | shaft 0.4 ratio 3.0 | 1.2 | 1.2 | PASS |
| placeMushroomColumn | spread | 2 | shaft 0.4 ratio 3.0 | 0.8889 | 0.8889 | PASS |
| placeMushroomColumn | control | 2 | shaft 0.4 ratio 3.0 | 7.439 | 7.439 | PASS |
| placeMushroomColumn | slenderness | 2 | shaft 0.4 ratio 3.0 | 22.08 | 22.08 | PASS |
| placeFoundation | area | 2 | pad 2.4 | 5.76 | 5.76 | PASS |
| placeFoundation | volume | 2 | pad 2.4 | 2.88 | 2.88 | PASS |
| placeFoundation | excavation | 1 | pad 2.4 | 5.76 | 5.76 | PASS |
| placeFoundation | load | 2 | pad 2.4 | 1152 | 1152 | PASS |
| placeFoundation | length | 1 | strip loop 10x8 | 36 | 36 | PASS |
| placeFoundation | line-load | 1 | strip loop 10x8 | 120 | 120 | PASS |
| constructHull | footprint | 5 | 10x6x2 | 60 | 60 | PASS |
| constructHull | gfa | 3 | 10x6x2 | 120 | 120 | PASS |
| constructHull | envelope | 3 | 10x6x2 | 312 | 312 | PASS |
| constructHull | volume | 3 | 10x6x2 | 360 | 360 | PASS |
| constructHull | compactness | 3 | 10x6x2 | 0.8667 | 0.8667 | PASS |
| constructRoof | area | 4 | picked 10x4 rectangle turned 0 deg | 40 | 40 | PASS |
| constructBasePlate | area | 5 | picked 10x4 rectangle turned 0 deg | 40 | 40 | PASS |
| constructOneWayRe | span | 2 | picked 10x4 rectangle turned 0 deg | 4 | 4 | PASS |
| constructSolidEle | volume | 4 | picked 10x4 rectangle turned 0 deg | 40 | 40 | PASS |
| constructSurfaceE | dim:dim-u | 2 | picked 10x4 rectangle turned 0 deg | 10 | 10 | PASS |
| constructRoof | plan | 2 | form1 pitch30 | 60 | 60 | PASS |
| constructRoof | rise | 2 | form1 pitch30 | 3.464 | 3.464 | PASS |
| constructRoof | slope-south | 1 | form1 pitch30 | 3.142 | 3.142 | PASS |
| constructRoof | heatLoss | 2 | form1 fabric | 13.86 | 13.86 | PASS |
| constructRoof | peakLoss | 2 | form1 fabric | 415.7 | 415.7 | PASS |
| constructRoof | slope-west | 1 | form2 pitch40 | 4.712 | 4.712 | PASS |
| constructExternalWall | length | 3 | (0, 0, 0)->(8, 0, 0) | 8 | 8 | PASS |
| constructExternalWall | grossArea | 3 | (0, 0, 0)->(8, 0, 0) | 28 | 28 | PASS |
| constructExternalWall | heatLoss | 3 | (0, 0, 0)->(8, 0, 0) | 6.72 | 6.72 | PASS |
| constructExternalWall | peakLoss | 3 | (0, 0, 0)->(8, 0, 0) | 201.6 | 201.6 | PASS |
| constructExternalWall | facade-south | 1 | (0, 0, 0)->(8, 0, 0) | 3.142 | 3.142 | PASS |
| constructExternalWall | facade-east | 1 | (0, 0, 0)->(0, 5, 0) | 1.571 | 1.571 | PASS |
| constructExternalWall | facade-north | 1 | (8, 6, 0)->(0, 6, 0) | 0 | 0 | PASS |
| constructBasePlate | perimeter | 3 | 12x8 attached () | 40 | 40 | PASS |
| constructBasePlate | bPrime | 3 | 12x8 attached () | 4.8 | 4.8 | PASS |
| constructBasePlate | heatLoss | 3 | 12x8 attached () | 28.8 | 28.8 | PASS |
| constructWindows | glazedArea | 3 | yaw 0.00 n=3 | 6.3 | 6.3 | PASS |
| constructWindows | wallArea | 3 | yaw 0.00 n=3 | 21.6 | 21.6 | PASS |
| constructWindows | wwr | 3 | yaw 0.00 n=3 | 0.2917 | 0.2917 | PASS |
| constructWindows | heatLoss | 3 | yaw 0.00 n=3 | 6.93 | 6.93 | PASS |
| constructWindows | peakLoss | 3 | yaw 0.00 n=3 | 207.9 | 207.9 | PASS |
| constructWindows | solarAperture | 3 | yaw 0.00 n=3 | 3.15 | 3.15 | PASS |
| constructWindows | facade-south | 1 | yaw 0.00 n=3 | 3.142 | 3.142 | PASS |
| constructWindows | facade-east | 1 | yaw 1.57 n=1 | 1.571 | 1.571 | PASS |
| constructWindows | facade-north | 1 | yaw 3.14 n=2 | 0 | 0 | PASS |
| constructReinforc-column | sectionArea | 3 | 0.3x0.3x3.0 | 0.09 | 0.09 | PASS |
| constructReinforc-column | volume | 3 | 0.3x0.3x3.0 | 0.27 | 0.27 | PASS |
| constructReinforc-column | selfWeight | 3 | 0.3x0.3x3.0 | 6.75 | 6.75 | PASS |
| constructReinforc-column | slenderness | 3 | 0.3x0.3x3.0 | 34.64 | 34.64 | PASS |
| constructReinforc-column | steelArea | 3 | 0.3x0.3x3.0 | 18 | 18 | PASS |
| constructReinforc-column | steelMass | 3 | 0.3x0.3x3.0 | 42.39 | 42.39 | PASS |
| constructReinforc-innerwall | volume | 2 | 5 t0.2 | 2.75 | 2.75 | PASS |
| constructReinforc-innerwall | selfWeight | 2 | 5 t0.2 | 68.75 | 68.75 | PASS |
| constructReinforc-innerwall | slenderness | 2 | 5 t0.2 | 13.75 | 13.75 | PASS |
| constructReinforc-innerwall | steelArea | 2 | 5 t0.2 | 8 | 8 | PASS |
| constructReinforc-innerwall | steelMass | 2 | 5 t0.2 | 86.35 | 86.35 | PASS |
| constructReinforc-outerwall | faceArea | 2 | 6 t0.25 ins0.16 | 18 | 18 | PASS |
| constructReinforc-outerwall | uValue | 2 | 6 t0.25 ins0.16 | 0.2062 | 0.2062 | PASS |
| constructReinforc-outerwall | heatLoss | 2 | 6 t0.25 ins0.16 | 3.711 | 3.711 | PASS |
| constructReinforc-outerwall | volume | 2 | 6 t0.25 ins0.16 | 4.5 | 4.5 | PASS |
| constructReinforc-outerwall | selfWeight | 2 | 6 t0.25 ins0.16 | 112.5 | 112.5 | PASS |
| constructReinforc-outerwall | facade-south | 2 | 6 t0.25 ins0.16 | 3.142 | 3.142 | PASS |
| constructOneWay | span | 3 | span 4 h 0.2 support 0 | 4 | 4 | PASS |
| constructOneWay | across | 3 | span 4 h 0.2 support 0 | 9 | 9 | PASS |
| constructOneWay | limit | 3 | span 4 h 0.2 support 0 | 20 | 20 | PASS |
| constructOneWay | effective | 3 | span 4 h 0.2 support 0 | 0.165 | 0.165 | PASS |
| constructOneWay | ld | 3 | span 4 h 0.2 support 0 | 24.24 | 24.24 | PASS |
| constructOneWay | volume | 3 | span 4 h 0.2 support 0 | 7.2 | 7.2 | PASS |
| constructOneWay | load | 3 | span 4 h 0.2 support 0 | 11.78 | 11.78 | PASS |
| constructOneWay | moment | 3 | span 4 h 0.25 support 3 | 107.7 | 26.93 | FAIL 1/3 |
| constructOneWay | steelArea | 3 | span 4 h 0.2 support 0 | 10 | 10 | PASS |
| constructOneWay | steelMass | 3 | span 4 h 0.2 support 0 | 282.6 | 282.6 | PASS |
| constructLineElem | length | 3 | L=6.0 n=4 order1 | 6 | 6 | PASS |
| constructLineElem | elementLength | 3 | L=6.0 n=4 order1 | 1.5 | 1.5 | PASS |
| constructLineElem | nodes | 3 | L=6.0 n=4 order1 | 5 | 5 | PASS |
| constructLineElem | dofs | 3 | L=6.0 n=4 order1 | 30 | 30 | PASS |
| constructSurfaceE | elements | 3 | 6x4 6x4 order1 | 24 | 24 | PASS |
| constructSurfaceE | sizeU | 3 | 6x4 6x4 order1 | 1 | 1 | PASS |
| constructSurfaceE | sizeV | 3 | 6x4 6x4 order1 | 1 | 1 | PASS |
| constructSurfaceE | aspect | 3 | 6x4 6x4 order1 | 1 | 1 | PASS |
| constructSurfaceE | nodes | 3 | 6x4 6x4 order1 | 35 | 35 | PASS |
| constructSurfaceE | dofs | 3 | 6x4 6x4 order1 | 210 | 210 | PASS |
| constructSolidEle | elements | 2 | (6, 4) h1.0 order1 | 8 | 8 | PASS |
| constructSolidEle | nodes | 2 | (6, 4) h1.0 order1 | 27 | 27 | PASS |
| constructSolidEle | dofs | 2 | (6, 4) h1.0 order1 | 81 | 81 | PASS |
| constructSolidEle | aspect | 2 | (6, 4) h1.0 order1 | 6 | 6 | PASS |
| box | area | 2 | 4x3 dragged to 2.5 | 12 | 12 | PASS |
| box | height | 2 | 4x3 dragged to 2.5 | 2.5 | 2.51 | FAIL 2/2 |
| box | volume | 2 | 4x3 dragged to 2.5 | 30 | 30.12 | FAIL 2/2 |
| box | surface | 2 | 4x3 dragged to 2.5 | 59 | 59.14 | FAIL 2/2 |
| sphere | surface | 2 | r=2.0 | 50.27 | 50.27 | PASS |
| sphere | volume | 2 | r=2.0 | 33.51 | 33.51 | PASS |
| sphere | diameter | 2 | r=2.0 | 4 | 4 | PASS |
| circle | circumference | 2 | r=2.0 | 12.57 | 12.57 | PASS |
| circle | area | 2 | r=2.0 | 12.57 | 12.57 | PASS |
| circle | diameter | 2 | r=2.0 | 4 | 4 | PASS |
| cylinder | base | 2 | r=2 h=3 | 12.57 | 12.57 | PASS |
| cylinder | volume | 2 | r=2 h=3 | 37.7 | 37.7 | PASS |
| cylinder | lateral | 2 | r=2 h=3 | 37.7 | 37.7 | PASS |
| cylinder | total | 2 | r=2 h=3 | 62.83 | 62.83 | PASS |
| arc | angle | 2 | ccw sweep 270 | 4.712 | 4.712 | PASS |
| arc | length | 2 | ccw sweep 270 | 9.425 | 9.425 | PASS |
| arc | ang:angle | 2 | ccw sweep 270 | 270 | 90 | FAIL 1/2 |
| polyline | perimeter | 3 | [(0, 0, 0), (4, 0, 0), (4, 3, 0), (0, 3, 0)] | 14 | 14 | PASS |
| polyline | area | 3 | [(0, 0, 0), (3, 0, 0), (3, 0, 4)] | 6 | 0 | FAIL 1/3 |
| rotate | angle | 3 | to 90 | 1.571 | 1.571 | PASS |
| rotate | ang:sweep | 3 | to 90 | 90 | 90 | PASS |
| scale1d | factor | 1 | factor 3 | 3 | 3 | PASS |
| scale1d | reference | 1 | factor 3 | 2 | 2 | PASS |
| scale1d | target | 1 | factor 3 | 6 | 6 | PASS |
| scale1d | ghost volume | 1 | factor 3 | 72 | 72 | PASS |
| scale3d | factor | 1 | factor 3 | 3 | 3 | PASS |
| scale3d | reference | 1 | factor 3 | 2 | 2 | PASS |
| scale3d | target | 1 | factor 3 | 6 | 6 | PASS |
| scale3d | ghost volume | 1 | factor 3 | 648 | 648 | PASS |
| copy | distance | 2 | n=1 | 6 | 6 | PASS |
| copy | copies | 2 | n=1 | 1 | 1 | PASS |
| copy | reach | 2 | n=1 | 6 | 6 | PASS |
| mirror | offset | 2 | (6, 0, 0)(6, 5, 0) | 8 | 8 | PASS |
| fillet | limit | 4 | corner 90 legs 4/4 | 4 | 4 | PASS |
| fillet | default (half shorter) accepted only if it fits | 4 | corner 30 legs 4/4 | 0 | 1 | FAIL 2/4 |
| chamfer | limit | 4 | corner 90 legs 4/4 | 4 | 4 | PASS |
| chamfer | default (half shorter) accepted only if it fits | 4 | corner 90 legs 4/4 | 1 | 1 | PASS |
| extrudeCrv | area | 3 | direction 0 deg to curve | 0 | 16 | FAIL 2/3 |
| extrudeWire | swept volume (profile area measured in 3D as the runtime does) | 2 | upright 4x3 profile, +Z | 0 | 24 | FAIL 1/2 |
| offsetSurface | area | 1 | horizontal 4x3 | 12 | 12 | PASS |
