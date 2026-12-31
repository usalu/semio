# Heating revision: Module 4 internal gains

Clip: `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/👥️internal-gains/🐍️.py` (Beat1 to Beat5).
Screenshots: `~/Desktop/semio-screenshots/heating-revision/internal-gains/` (`before_*`, `after_*`).

## Defects found in the baseline renders and what was done

| Beat | What was weak | What was done |
| --- | --- | --- |
| 1 Winter house | House small and empty in a big canvas; only a laptop desk upstairs (no person), floating labels without leaders, tiny pastel loss dashes, grey thermometer without a value, no winter feel. | House scaled 1.3 to 1.4 and lifted so the caption never touches the ground. Ground strip, snow drifts and a snow cap on the roof, a catalog park bench, a catalog parked car and a shivering passer-by (all at the house metre, `winter-clear-night` casts), falling snow (scene-time updater, no restart between plays). Upstairs: the seated office worker at the desk with laptop plus the tower server; downstairs: sofa, standing person, pendant lamp with light rays. Labels now sit next to their source on thin leaders with anchor dots. Live thermometer with `θe` drifting 4 to -5 °C, `θi = 20 °C` in the roof space, tipped loss arrows behind the flowing particles, DIN tag moved off the loss track. |
| 2 Persons | Room only 4 m wide with an empty right half, the readout sat on the plume, the card floated alone. | Shared 5 m office (window wall, worker, bookshelf, lamp, tower server, floor box). Readout with leader to the chest, clear of the plume. New 120 W split bar (sensible 80 W + latent 40 W) that explains "two thirds": it appears in clause 1 at mid height and slides down when the watt card fades in. |
| 3 Equipment | The sofa/furniture was crossed by the floor cable run (floor cable under the chair and legs), readouts in a bare column. | Floor box beside the desk; cable 1 runs straight to the server, cable 2 up the desk's far leg and along the desk top to the laptop, so nothing is crossed. Balance bar of the three sources builds beside the room (80 W recap grows with the room, laptop 60 W and server 90 W follow the power-up), device names on leaders. |
| 4 Lighting | Wide room with a sofa, lamp readout beside the shelf, no summary. | Same office, lamp warm-up clip, rays and lit patch sized in metres, plumes placed clear of the server and shelf, balance bar with the lighting segment growing in step with the live `Q̇i,l` readout. |
| 5 Sum and density | Three tiny icons over bars in the left half, right half empty, plan a bare rectangle. | Same office section with all three sources flashing in turn while the stack grows (80, 60 + 90, 60 W), tokens fly into the formula (morph ids unchanged), then the office cross-fades into a furnished 5 m x 4 m plan (worker, shelf, server, lamp plan casts, window gap) with dimensions and the live `q = 290 W / 20 m² = 14.5 W/m²`. |

## Catalog additions (manifest `🧍️staffage/🔣️.json`)

`heating-internal-gains-passer-by-night` (standing adult, shiver, winter night), `-bench-night` (park bench), `-car-parked` (city car), `-plan-worker`, `-plan-shelf`, `-plan-server`, `-plan-lamp` (plan viewpoint, heated winter). Tried and dropped: hornbeam hedge with snow (reads as icy blocks), miscanthus (no 1:50 or 1:100 representation).

## Physics and data checks

- 80 + 60 + 90 + 60 = 290 W, 290 W / (5 m x 4 m) = 14.5 W/m² (numpy cross-check in the test).
- 80 W / 120 W = 2/3 of a seated person's output, matching the narration "two thirds".
- Bars use one scale (0.01 u/W): the 80:60 ratio of the segments is asserted.

## Tests

- `🧪️tests` (content): one metre per piece, lamp height in metres, every piece inside the room and not overlapping, cable keep-out (shelf, server, under the desk) and endpoints, worker upstairs on the deck with everything inside the house walls, window spans the wall, numbers via numpy, every cast named exists in the manifest, every morph id defined and used.
- `🎪️tests` (layout): formula edge buff, DIN caption on one line, office and stack above the formula band, columns (room, tokens, stack, values, card) do not share x, Beat 2 card/bar clear of the room, plan left of the density panel.
- Shared `🧪️architecture` heating test for internal-gains furniture was moved from the removed `B2_FURNITURE`/`_furnishing` constants to the office pieces with the catalog size oracle.
- `LAYOUT_CHECK=1` renders: only the pre-existing "caption has N lines" notices remain (caption fits), no object overlaps.
