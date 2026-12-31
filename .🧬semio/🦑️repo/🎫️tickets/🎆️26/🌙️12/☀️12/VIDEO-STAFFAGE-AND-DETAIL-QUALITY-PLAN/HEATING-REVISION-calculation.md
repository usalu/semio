# Heating revision: calculation clip

Scope: `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/🧮️calculation/` (ReviewingHeatLosses, Scene2, ReviewingHeatGains, Scene4, UltimateEnergyBalance, AnlagenVerluste). Baseline = 6 fps `-ql` renders (`base`), iterated through `c1`-`c8`; every beat reviewed as contact sheets, plus `LAYOUT_CHECK=1` renders (`c6`, `c7`). Before/after frames: `~/Desktop/semio-screenshots/heating-revision/calculation/`.

Reference vocabulary used: catalog casts (`shared-radiator-winter`, bookshelf, three-seat-sofa, domestic-cat, japanese-maple in the `autumn-snow` pose, office worker, reader, pendant lamps, boiler, cylinder, thermostat), the `_home` composition built on `house_section` / `furnish_house` / `real_room_section` / `window_glyph` / `section_material` / `construction_layers`, theme colours only (`PASTEL_*`).

## New casts (manifest `🏗️authoring/🎨️visuals/🧍️staffage/🔣️.json`)

| Cast | Asset / pose | View |
|---|---|---|
| `heating-calculation-maple-snow` | japanese-maple, `autumn-snow` | dark-line elevation (outdoor greenery, snow on the crown) |
| `heating-calculation-sofa-winter` | three-seat-sofa, `unoccupied` | thermal, `indoor-heated-winter` |
| `heating-calculation-bookshelf-winter` | bookshelf, `loaded` | thermal, `indoor-heated-winter` |
| `heating-calculation-cat-winter` | domestic-cat, `sitting-tail-wrapped` | thermal, `indoor-heated-winter` |

The catalog had no heated-winter variant of these pieces (the existing ones use `office-neutral`). A hornbeam hedge cast was tried and dropped: its snow pose reads as a picket fence.

## Per scene

### ReviewingHeatLosses
- Weak: house at scale 0.75 in the upper-left third, bare, no ground, right 60 % of the canvas empty, ventilation shown as a tiny stub wall far below the house, readouts floating, window opening unrelated to the house.
- Done: `_home` house at scale 1.05 (storey metre 0.504 u/m) with ground, snow cover, layered earth, maple, radiator, bookshelf, pendant lamp, sofa, office worker and reader. Heat-loss lanes per envelope part (`_loss_lanes`): arrow weight 2 + 0.018 pt/W of the lane, particle count follows the lane watts, label with name and U·A·Δθ watts (Dach 356, Außenwand 1003, Fenster 660, Boden 240 W; the door's 52 W is part of the 2300 W but has no drawn lane). The ventilation beat opens the real upper-left casement (the window's transmission lane is faded) and shows warm air leaving at the head and cold air entering at the sill. Right column: `Q_T` formula and counting readout, `Q_V` formula and readout, sum rule and `Q_l = 3800 W` with the two readouts flying into the slot. `Q_V` is now tan (`PASTEL_PURPLE`) against cyan for `Q_T`.

### Scene2
- Weak: house at 0.48 and a 0.13 wide stub wall as the "Lüftung" icon, empty lower half, tiny degree-day chart.
- Done: two houses of the same scale (0.8) on one snow-covered ground, maple between them. Left: transmission lanes; right: the same furnished house with its upper casement open and warm/cold exchange. `H = Q̇/Δθ` sits in the gap, `H_T`/`H_V` readouts under the ground with a 0.55 gap to the labels. The degree-day chart grew from 7.0 x 2.25 to 7.6 x 3.5 u (right column moved to x = 2.5); the equation morphs and transition ids are unchanged.

### ReviewingHeatGains
- Weak: two 1.5 x 1.1 u rooms with little in them.
- Done: rooms 3.1 x 1.75 u at the real room metre. Solar room: low winter sun (`_winter_sun`: 1.5 u in front of the glass, rays land inside the room at 25-33 deg elevation), sun patch on the floor with a cat in it, radiator, sofa, lamp. Internal room: person, bookshelf, pendant lamp, desk with laptop, radiator; ripples from person, laptop and lamp as before. Labels are two-line so the text column fits; `Q_g` box moved left of the brace.

### Scene4
- Weak: chart only, sun/moon floating above the curve.
- Done: night hours shaded, an hour cursor with dots on both curves, a small furnished house in the top right whose air tint follows `gain/loss` of the sweeping hour. Legend and readouts re-spaced. Numbers unchanged (η 0.90 / 0.97).

### UltimateEnergyBalance
- Weak: house at 0.85 with one person, lamp, heater; huge empty canvas.
- Done: `_home` at scale 1.2 (without the left radiator) with ground, sun rays through both left windows, ripples from worker, reader and lamp, a front radiator (thermostat cycle) that arrives with `Q_h`. A balance bar chart grows on the right: `Q_l` (16 000) next to a dashed frame filled by `eta·Q_g` (4 500, grows from the top) and `Q_h` (11 500, grows from the base), so the difference is literally the heating demand. The four morph transitions into the master equation are untouched.

### AnlagenVerluste
- Weak: label rows touched the fraction ink (up to 0.06 u), roof eave near the frame edge, thermostat on the floor, plant house with a single person.
- Done: house shifted +0.25 (`_HOUSE_DX`); row pitch 0.72 (`rows_y`), formulas size 17, names size 14, lifted 0.23 — measured gap ≥ 0.03 u in the layout check. Bar base/height -1.40 / 3.30. Earth, snow and layered soil around the cellar, sofa in the heated room, thermostat at the catalog mounting height (the cast already carries it), heated label moved off the thermostat label.

## Tests

`🧪️tests/🐍️.py` + `🧪️tests/🔣️.cases.json` (22 tests, all green): envelope watts vs numpy (Σ U·A·Δθ = 2311 W ≈ 2300), lane geometry through each part, arrow weight vs watts, furniture inside the house at catalog size (`staffage_height`), new casts exist in the catalog with real poses, ground fade strips vs numpy interp and snow outside the footprint, winter-sun elevation 20-40 deg and landing inside the room, G_t = 3500 Kd/a (numpy sum and scipy trapezoid), η 0.90 / 0.97 (scipy trapezoid), system-loss chain `Q_E = (Q_h + Q_ce + Q_d + Q_s) / 0.95` (numpy), balance bars add up and readouts keep apart, Anlagen row spacing, overview-house casements spanning the wall (numpy), Scene2 chart clearing right column and equation row. Removed with the retired `_window_wall`: the stub wall tests. Shared `🧪️architecture` heating tests: `calcGains` / `calcLosses` cases updated to the new gain-room size and house call (13 / 13 green).

Pre-existing, not touched: `🔀️morph/🧪️tests` needs `jsonschema` (missing), caption "N lines" layout warnings from `LAYOUT_CHECK`, frozen readout copies overlapping their live originals while they fly (intentional).

## Open points

- Frames reviewed at 854 x 480 only; final-quality (1080p) line weights of the new lanes (down to 2.0 pt) not re-checked.
- `PASTEL_BLUE` and `PASTEL_CYAN` are the same theme colour; the `Q_T`/`Q_V` split relies on the tan `info` colour.
- The η formula slides (Scene4 end, Scene2 end) stay text-only on purpose.
