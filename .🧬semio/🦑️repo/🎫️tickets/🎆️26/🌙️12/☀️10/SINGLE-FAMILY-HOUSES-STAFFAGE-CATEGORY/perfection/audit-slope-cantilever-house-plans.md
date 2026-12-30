# 🔎 Audit: slope-cantilever-house, floor plans, sections, elevations (2026-12-23)

Independent read-only audit. Coordinates are the layout frame of the `plan` viewpoint (metres). Levels from `building.storeys` (cellar −3.05, ground 0.15, upper 3.35). PNG folder: `🗑️generated/slope-cantilever-house/`. Evidence names the PNG file, or the JSON id.

## Views opened

- Plans 1:50: ground (full, enlarged crop 3×, German upper crop 2×), upper (English crop 3×, German crop 2×), cellar.
- Plans 1:100: ground, upper, cellar.
- Sections 1:50: A, B, C. Sections 1:100: A, B, C.
- Elevations 1:50: west, east, south, north. Elevations 1:200: east, south, north. Elevation 1:500: north.

## Findings

| # | Location | What is wrong | Evidence | Severity |
|---|---|---|---|---|
| 1 | South elevation, loggia end (x = 9.88, y −3…3) | Elevation draws a glazed curtain wall with 4 × 2 mullions and the loungers visible behind it. Plan and section A show a solid end wall. The JSON has no opening on x = 9.88. | `s50.south-elevation.png`, `s200.south-elevation.png` vs `s100.upper-floor-plan.png`, `s100.section-a.png`; `openings` of upper-floor has none at x 9.88 | high |
| 2 | West (north-face) elevation, x −4.65 / −3.40 / −2.15 | Elevation shows 14 small windows. Plan has 11 (`tiny-window-west-1…14`). The three extra windows sit over the stair flight (x −5.11…−1.6, y −2.6…−1.6), where the plan has no opening. | `s50.west-elevation.png` (1.25 m rhythm: 14 windows at px 445…1630) vs `upper-floor` openings `tiny-window-west-*` | high |
| 3 | Red pipe column, x ≈ 4.3, below upper cantilever | Column ends in the air: its foot is 0.5 m above the terrace deck (0.00) and about 1.0 m above the slope under it. It has a bar base but no foundation. | `s100.section-a.png` (foot px 752, deck 785, slope 815); `s50.west-elevation.png` (foot px 770, deck 808); `s200.east-elevation.png` (0.5 m above terrace) | high |
| 4 | Cantilever, x 0…9.9 (master, dressing, master bath, loggia) | Structure text says two 250 × 3700 bridge walls carry the cantilever back 8 m over the lower storey. No cut bridge wall appears below the upper floor in section C (cut at x ≈ 5.2). The side walls at y ±2.6 under the box are light lines (beyond). Section A shows only the pipe below x > 0. | `s100.section-c.png`, `s100.section-a.png`; `building.cantilevers[slope-cantilever]`, `structure.assumptions` | high (structure not readable; uncertain whether the model contains the walls) |
| 5 | Stair void, x −6.19…−1.6, y −2.6…−1.6 (cellar, ground, upper) | Cellar flight and ground flight stack in the same void, both rising east. Cellar flight arrives in the entrance notch at x −1.6. The upper flight starts at x −6.19 in the corridor corner. Going cellar → upper means about 7 m around the opening (entrance → passage at x −3.6 → corridor → corner). No landing joins the flights. | `stair-cellar`, `stair-upper` outlines (both identical); `s100.section-b.png` (two stacked flights); `s50.ground-floor-plan.en.crop-0.42-0.7.png` ("up" W, "down" E) | high |
| 6 | Upper bathroom, toilet (x −5.85…−5.45, y −2.6…−2.0) and basin (x −6.6…−6.0) | Fixtures stand over the lower stair outline (x −6.19…−5.11). The upper plan draws the flight only from x −5.11, so the stair under the bath is missing from the drawing. | JSON `bath-toilet`, `bath-basin`, `stair-upper.outline`; `s100.upper-floor-plan.png` (stair starts at the well edge) | medium |
| 7 | Kitchen, x −7.6…−4.2, y 2.85…7.0 (14.1 m²) | No window or door to outside. Daylight is borrowed from the dining room through a 4.15 m open passage. West wall faces the slope. | JSON `openings` of ground-floor: `kitchen` only in `door-pantry`, `passage-kitchen-dining`, `passage-kitchen-living`; `s100.ground-floor-plan.png` | medium |
| 8 | Entrance hall, x −3.6…−0.4, y −1.45…2.6 (14.3 m²) | Only a coat wardrobe (0.6 × 2.2) and a bench (0.45 × 1.0) are in 14.3 m². About 12.5 m² is empty floor under the cantilever. | JSON `coat-wardrobe`, `hall-bench`; `s100.ground-floor-plan.png` | medium |
| 9 | Entrance route, east face, door x = −0.2, y 0.2…1.3 | The door faces a forecourt under the cantilever, but no path is drawn from the access (SE, y ≈ −7) to it. The forecourt is a dashed strip. Arrival is not legible. | `s100.ground-floor-plan.png` (Access, Lawn, Forecourt; dashed outline) | medium |
| 10 | Flat roof of the ground block (y 2.85…12, +3.35) | Roof sits level with the upper floor. Child-room windows (`window-child-1/2`, y = 2.8, sill 0.8) open onto it at 0 m distance. No guard, no door, no stair. | `s100.upper-floor-plan.png` (Flat roof box); `window-child-*` | medium |
| 11 | Daylight rule vs `heightM` | Tiny windows have `heightM` 0.4 with `sillM` 1.4. Section shows the glass 0.4 m high at 1.4…1.8 (so `heightM` is the glass height). The rule's `(height − sill)` then gives a negative area for the tiny windows, and 0.8 m instead of 1.6 m for child windows. Daylight figures cannot be reproduced as written. | `s50.section-a.png` (squares at px 444…472); `window-child-1` (1.6 / sill 0.8); `tiny-window-*` (0.4 / sill 1.4) | medium (uncertain: depends on the validator's reading) |
| 12 | Terrace edge, x ≈ 5.7…6.0 | Bar of 0.3 m × 1.2 m stands from the terrace edge down into the slope, neither wall nor column, with no foot. | `s100.section-a.png` (bar px 1355…1372); `s50.west-elevation.png` (px 1385…1405) | medium |
| 13 | Isolated slab, section C, y ≈ −6…−4.6, level 0.00 | Slab 1.25 × 0.15 m stands on the slope with no connection. | `s100.section-c.png` (px 378…465, 790…800) | medium |
| 14 | Curved pipe, x ≈ 6…8.4, east side | Foot is a hook / bulb shape in the slope, not a base plate; pipe ends above and below the deck line in different views. | `s50.west-elevation.png` (px 1797…1880, 935…985); `s200.east-elevation.png` (foot px 420…490) | low |
| 15 | North (uphill) elevation, `s50/s200/s500` | Uphill terrain is a flat-topped solid box (top +3.2, bottom ≈ −4.8 at 1:500). West and east elevations draw a sloped terrain line. | `s500.north-elevation.png`, `s200.north-elevation.png` vs `s50.west-elevation.png` | low |
| 16 | Cellar stair foot, x −6.19, storage corner | Plan shows no wall between storage corner and the flight, but JSON has no opening there. Data and drawing disagree. | `s100.cellar-plan.png`; cellar `openings` has only `door-technical` | low |
| 17 | Upper stair well, y −2.6…−1.6 | Open well runs along the corridor edge (y −1.55) with no balustrade or handrail drawn. | `s100.upper-floor-plan.png`; `s50.upper-floor-plan.de.crop-0.5-0.6.png` | low |
| 18 | Dimension chain, 1:100 ground plan (right side) | Segments of the 9.00 chain sum to 8.75. The 6.00 chain sums to 6.25. The 0.25 m offset sits at y ≈ 3.0…3.25 and is not ticked. | `s100.ground-floor-plan.png` (labels 0.80, 2.00, 2.00, 0.40, 1.77, 1.78 / 1.95, 1.10, 0.30, 1.10, 1.80) | low |
| 19 | Upper corridor, x −1.6…3.2, y −2.6…−1.5 | 4.8 m strip carries 5.3 m² and leads only to the master door. Corridor totals 11.6 m² (16 % of 72 m² upper net). Dead-ended circulation. | JSON `corridor` polygon (upper); `s100.upper-floor-plan.png` | low |
| 20 | Bathrooms | Only 0.4 × 0.4 m slits (`tiny-window-east-8/9`, `tiny-window-west-1/2`) give daylight. | JSON | low |

## Checked and fine (no finding)

- Stair riser, going and 2R+G: 0.1778 × 18 = 3.20 m = level difference 0.15 → 3.35; going 0.27; 2R+G = 0.626.
- Dressing and master bath are reached only through the master bedroom (ensuite, `ensuiteOf: master`).
- Ground WC: toilet front clearance ≈ 0.8 m, basin–toilet gap 0.7 m (JSON outlines).
- Kitchen run 4.15 m long; island to run 1.1 m (JSON outlines).
- Dining table 1.0 × 2.4 m with six chairs (JSON outlines).
- Door swings of child-1, child-2 and WC checked against the nearby fixtures in the JSON outlines: no overlap found.

## Not verified

- Whether the structure model holds the bridge walls (finding 4) — only the drawings were read.
- Whether the validator treats `heightM` as top or glass height (finding 11).
- Exact headroom under the upper bath (flight height 0.7 m at x −5.11, slab 3.35): estimated ≈ 2.1 m, not measured on a 3D model.
