# 🔍 Audit: corner-football-house, floor plans, sections, elevations (read-only)

Source: `K/assets/corner-football-house/🔣️.json` (read by `draw.ts` via `../assets`, not the published file). Renders in `P/🗑️generated/corner-football-house/`.
Read-only audit: no asset or source file was edited, no git command run. `K/perfection/corner-football-house.md` was not read.

## Views opened

- 1:50 full sheets, ground and upper plan. **Note:** these PNG names now hold the German render (the last `draw.ts` run with `DRAW_LANGUAGE=de` overwrote the English file).
- 1:50 English crops, ground plan (4 crops, zoom 2) and upper plan (4 crops, zoom 2).
- 1:50 German crops: not rendered. German checked on the full 1:50 sheets only.
- 1:100 English ground and upper plans (full).
- Sections A-A, B-B, C-C (full), plus B-B crop for dimensions.
- Elevations west, east, south (full). North not opened. Roof plan not opened.

Dimension chains verified and closing: ground north 1.00+2.00+1.00+3.00+0.80+2.80+0.73 = 11.33 m (outer face 5.0 → 16.33); upper bottom 28.30 vs 28.29; section B-B 0.15+2.80+0.45+2.80+0.55+1.10+2.90 = 10.75 m.

## Findings

| # | Location | What is wrong | Evidence | Severity |
|---|---|---|---|---|
| 1 | Ground, `hall` (Eingangsdiele) | 22.8 m² entrance hall whose only fixture is a bench 0.45 × 1.50 m. Walking space with no programme. | JSON ground `hall` areaM2 22.82; fixture `hall-bench` only; 1:50 crop 0.75-0.7 | high |
| 2 | Upper, `gallery` (Galerie) | 25.5 m² room that is mostly circulation: four doors, a terrace door, the stair head. Only furniture: `gallery-armchair` 0.8 × 0.8 m and `gallery-shelf` 2.7 × 0.35 m. | JSON upper `gallery` areaM2 25.52; fixtures `gallery-armchair`, `gallery-shelf`; 1:50 crop 0.75-0.3 | high |
| 3 | Upper, all windows `us-north-window-1…30`, `us-south-window-1…22` | Facade openings are 0.4 m high slots (sill 0.9 → top 1.3; sill 1.8 → top 2.2; `heightM` is the top). Bedrooms get almost no view. Child 2 has no exterior wall at all; its light comes only through the loggia. | JSON `heightM` − `sillM` = 0.40 on every slot; section B-B shows two 0.4 m slots; south elevation shows 18 small squares in two rows | high |
| 4 | Upper, `corridor-upper` | 1.2 × 12.2 m corridor (x 6.65–7.85, y −5.0…7.2) for 3 doors and a linen store. The last 2.9 m beyond the child-3 door (y 4.3…7.2) is a dead end at `us-south-window-5`. | JSON corridor-upper outline; 1:50 crop 0.3-0.3 | medium |
| 5 | Upper, double-height void (X-hatched) | About 43 m² void (x 7.85–14.0, y 0.125–7.2), walled on three sides, no roof light or guard drawn. Its edges (x 7.85, x 14.0) cut across the ground open-plan kitchen (5.4–8.6), dining (8.6–12.4) and living (12.4–17.9). Upper walls at x 7.85 and x 14.0 stand over that space with no wall or beam below in plan. | Upper 1:50 crop 0.3-0.3; JSON upper `corridor-upper`, `dressing` walls; ground plan without partitions there | medium (structure uncertain) |
| 6 | Section B-B vs upper plan | The B-B cut (x ≈ 12.0, from the B marker on the 1:100 upper plan) lies inside the void. The 1:50 section shows the 3.40 floor slab continuous except a gap of about 1.4 m, while the plan void is about 7.1 m long. One of the two is wrong; I cannot tell which from the sheet. | section-b.png, B-B crop 0.2-0.42 (gap read at ±0.2 m) | medium (uncertain) |
| 7 | Ground, `guest` | Only real window is east (x 5.2, y −6…−4, sill 0.9, top 2.4). Desk `guest-desk` (x 5.4–6.0, y −5.9…−4.5) covers 1.4 m of that 2.0 m window. North has three 0.4 m slots. | JSON gf-east-window-2, guest-desk; ground 1:50 crop 0.3-0.7 | medium |
| 8 | Ground, `hall` / `living` | Stair foot (`main-stair` outline x ≤ 15.6) is 0.25 m from the living passage `passage-hall-living` (x 15.85–17.05 at y 0). Arrival from the entrance to the living room runs over the stair foot landing. | JSON stairs[0].outline, openings passage-hall-living | medium |
| 9 | Upper, dressing and master-bath walls | Walls at x 14.0 (y 0.125–7.2) and x 17.0 (y 3.55–7.2) stand over the open ground living room (12.4–17.9 × 0.125–7.2) with no partition below. Beam or column not shown. | JSON upper `dressing`, `master-bath`; ground `living` outline | medium (structure uncertain) |
| 10 | Upper, `loggia-east` (27.4 m²) | 1.9 m × 14.4 m loggia reachable only through three children's rooms; no door or stair to outside. Outer edge at x 0.1 has a heavy line with no balustrade in the JSON. Balustrade status uncertain. | JSON upper `loggia-east`, sliding glazing openings; 1:50 crop 0.3-0.7 | medium |
| 11 | Ground, `wc` and `shower` | Upper and ground toilets have sliding doors directly in line with the toilet. Ground WC door x 13.85–14.65 at y −5.225; upper WC toilet x 14.03–14.43 with door at y −2.825, visible from gallery. | JSON door-wc, door-wc-upper; fixtures wc-upper-toilet | low |
| 12 | Upper, child 1 and child 2 doors | Swing sectors end 0.10 m (child 1, wardrobe top y −4.4 vs sector y ≥ −4.3) and 0.15 m (child 2) from the wardrobes. Passes the rule, but tight. | JSON door-child-1, door-child-2; wardrobes child-1-wardrobe, child-2-wardrobe | low |
| 13 | Upper, `study` | 19.6 m² study with desk, a 2.0 × 0.9 m sofa against the gallery wall and a shelf. Reads as a lounge. | JSON study fixtures study-desk, study-sofa | low |
| 14 | Upper, `roof-stair` | 1.0 × 4.9 m stair along the south facade on the terrace (x 21.75–26.61, y −7.2…−6.2). Where it arrives (roof level) is not verified; roof plan not opened. | JSON fixture roof-stair; upper 1:100 "up" label | low (uncertain) |
| 15 | Upper, main stair | Upper plan stair arrow has no "down" label; the ground plan has "up". | Upper 1:100 stair arrow with no label | low |
| 16 | Ground, technical room (`technical`) | Plant room with two north windows (gf-north-window-6, 7 at x 11.7–13.3). Low but unusual for plant space. | JSON openings | low |
| 17 | Ground, entrance path | Entrance door on the sloping east wall (`gf-west-door-1`, x 18.3–18.6, y −1.6…−0.5). No path or steps from the carport are drawn. | JSON gf-west-door-1; ground 1:50 crop 0.75-0.7 | low (uncertain) |
| 18 | Ground, stair wall | Hatched wall at y ≈ −1.3 along the stair's south side from x 10.38 (free end) to 13.65. | Ground 1:50 crop 0.3-0.7 | low (uncertain) |
| 19 | Elevation west, title | Title says "corner street, cantilever". The drawing shows no cantilever. The 5.1 m loggia overhang on the west may be meant. | elevation-west.png | low (uncertain) |
| 20 | Elevation east, title | Title says "rear garden". The entrance and carport are on the east side. | elevation-east.png; JSON gf-west-door-1 | low (uncertain) |
| 21 | Dimension, upper left chain | Segments 4.78 + 4.85 + 4.78 = 14.41 m against overall 15.20 m. Different datums (centre vs outer face), not labelled. | Upper 1:100 left chain | low |
| 22 | Ground, label | "Shower room 8.4 m²" label touches the shower shelf rectangle in the 1:100 plan. | Ground 1:100 | low (uncertain) |
