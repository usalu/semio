# 🏊️ Plans audit: courtyard-pool-house

Read-only. Own findings first; the author's report `courtyard-pool-house.md` was read only after them (see the last section). Measures are from `assets/courtyard-pool-house/🔣️.json` `building.storeys[].layout` (plan frame, metres) unless stated. Image files are in `perfection/🗑️generated/courtyard-pool-house/`.

## Findings

| # | Location | What is wrong | Evidence | Severity |
|---|---|---|---|---|
| 1 | Ground, `hall` "Entrance hall" | 27.4 m² room with only a coat wardrobe (0.5–2.5 × 0.65–1.25) and the cellar stair well (4.48 × 1.0) in it; about 21.7 m² of floor is empty. This is the empty 30 m² hall the brief bans. | areaM2 27.4; fixtures `coats`; `stairs[cellar-stair].outline`. Views: 1:50 ground EN, crops 0.35/0.35 and 0.35/0.65, 1:100 ground. | medium |
| 2 | Ground, `wc`, `bath`, `laundry`, `master-bath` | Four wet rooms in four separate places (wc centre-north 2.7–4.9 × 1.35–3.35; guest bath far west 0.4–2.4; master bath east 9.3–11.9; laundry centre 3.6–5.8). No shaft or shared wall is planned for them; the guest bath and master bath are 7.8 m apart. Judgement against brief rule 2 ("wet rooms stacked, sharing shafts"). | Room outlines in the JSON; 1:100 ground. | medium |
| 3 | Ground, `child-1`, `child-2` | Bed headboards stand on the south window wall and lie partly under its window. Child-1 bed x 2.5–3.4 under `window-west-2` (x 3.0–5.2, sill 0.9): 0.4 m overlap. Child-2 bed x 5.9–6.8 under `window-west-3` (x 6.5–8.7): 0.3 m overlap. | Fixtures `child-1-bed`, `child-2-bed`; openings `window-west-2/3`. Crop 0.45/0.97. | low |
| 4 | Ground, `bath` | Open shower 0.9 × 0.9 (x 1.5–2.4, y −9.25…−8.35) with no screen or door. Its nearest edge is 0.10 m from the swing of `door-bath` (sector x 1.1–1.9, y −8.25…−7.45). | `bath-shower`; `door-bath` hinge end at 1.9, leaf 0.8. | low |
| 5 | Ground, `corridor` west end | Corridor runs 0.7 m past the bath door (x 0.4–1.1) and ends at the wall with `window-north-2`: a dead end. | Corridor outline x 0.4; `door-bath` at 1.1–1.9. Crop 0.2/0.5 and 1:100 ground. | low |
| 6 | Outside, entrance stair (`entrance-rail`) | The 2.0 m wide entrance flight has its handrail on one side only; the other edge is open. | Crop 0.2/0.5 at zoom 4; script `entrance-rail` at one Z. Measured on the image, not in JSON. | low |
| 7 | Ground, bedroom corridor | 3.0 m sliding opening to the court (x 8.0–11.0, y −5.95, sill 0.0) turns the bedroom corridor into a glazed outside gallery. Not wrong per se; the purpose is not stated in the layout. | `sliding-west-leg-court-1`. Judgement. | low |

Uncertain, not reported as a defect: the living-room facade in `elevation-south` and `elevation-east` shows a row of five 0.4 m windows (1.5 m sill); the plan has three on each living wall (x 14.7, 15.4, 16.8). I could not fix the facade with certainty, so the count is unsettled. The north facade (x 0.2: 5 windows plus door) and the bedroom-wing south facade (y −11.55: 4 windows, 1.2/2.2/2.2/1.2 wide) agree between plan, layout and `elevation-north` and `elevation-west`.

## Measured, no finding

Dimension chains add up: top 1.50+1.80+0.50+2.00+10.70+4.00 = 20.50; left 23.00 = 11.50+11.50 with the inner chain 1.2+5.8+1.5+0.8+1.4+1.1+2.6+2.0+1.2+0.8+1.8+1.2+1.6 = 23.0; bottom 16.5 matches the four bedroom-wing window groups. Cellar stair 17 × 0.1765 = 3.00 m, going 0.28, 2R+G 0.633, width 1.0. Circulation (hall + corridor) 19 % of net. Door swings and toilet/basin clearances clear. North arrow consistent on all sheets. Room areas on the drawings match the outlines.

## Views opened

1:50: ground-floor plan in German (whole) and English (whole); cellar plan in German (whole) and English (crop 0.5/0.5); ground enlarged English crops 0.35/0.35, 0.65/0.35, 0.35/0.65, 0.65/0.65 (zoom 3); dimension-chain crops 0.45/0.03, 0.8/0.03, 0.45/0.97, 0.2/0.5 (zoom 4). Sections A, B, C, D; elevations north, south, west, east.
1:100: ground-floor plan; cellar plan. 1:200: ground-floor sheet. 1:500: ground-floor sheet.
Not opened: 1:200 and 1:500 cellar sheets (not rendered).

## Author's report, read afterwards

`courtyard-pool-house.md` claims the hall/kitchen/corridor changes, the cellar stair (17 × 176.5 mm, 280 mm going), the cellar doors, and the dimension chains; those agree with the JSON and drawings. It does not mention the empty hall (finding 1), the unstacked wet rooms (finding 2) or the bed-under-window overlap (finding 3); those are not covered there.
