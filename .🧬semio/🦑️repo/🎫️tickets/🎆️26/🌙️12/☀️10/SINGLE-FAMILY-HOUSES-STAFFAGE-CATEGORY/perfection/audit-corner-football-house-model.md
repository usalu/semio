# 🔎️ Model audit: corner-football-house (independent, read-only)

Scope: 3D model only (r3-sheet renders of `🔣️.json`, body list at 1:50 = 396 solids, 1:100 = 286, 1:200 = 162, 1:500 = 83). No asset, source or git change. Findings made before reading `corner-football-house.md`.

PNG folder: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/🗑️generated/r3-sheet/file/`, files `corner-football-house.s<scale>.body.three-quarter.turn<DEG>-tilt<DEG>.no-rig.no-labels.png` (named below as `s50 t45/28` etc.).

Views opened: 1:50 turns 0, 45, 90, 135, 180, 225, 270, 315 (tilt 28); 1:50 from above (turn 45, tilt 70); 1:50 from below (turn 45, tilt -20); 1:100, 1:200, 1:500 (turn 45, tilt 28). Not opened: `draw.ts views` (not run), `--cut` roof-off view (an older file exists, not judged), 1:50 plans.

Measurements: solid list read from the JSON (`volumes.50.body`); no solid-level intersection test was run, so overlap/float findings are visual only.

| # | Location | What is wrong | Evidence | Severity |
|---|---|---|---|---|
| 1 | Site plinth (all solids `terrain-subsoil`, `terrain-soil`) | Terrain is a flat, hard-edged extruded block with vertical sides and a dark stepped plinth; it reads as a model base, not ground. No slope or transition to the lawn. | s50 t0/28 (plinth y≈1160–1275); s50 t45/28 (left/front plinth) | medium |
| 2 | Pool (`pool-water`, role `ground`) | Water surface renders in the same mauve-grey as the court/roof paving; it does not read as water. | s50 t45/28 (small inset, right, x≈1260–1380 y≈400–510 in s50 t45/70 top view) | medium |
| 3 | Cage arch feet at the roof edge (`us-north-cap-*`, arch ribs) | Ribs end in hooked/curled stubs at the parapet; the foot detail looks crude next to the straight frame. | s50 t45/28 (arch ends x≈980 y≈100, x≈1650 y≈420) | medium |
| 4 | Cage net drop cords at the east end | Thin vertical cords hang down past the roof edge onto the terrace, floating with no fixing. | s50 t45/28 (x≈1300–1700, y≈380–640) | medium (uncertain whether they reach a fixing) |
| 5 | Lower-storey terrace railing (`terrace-railing-glass` / rail at NW roof) | Railing ends in a curled hook and a small plate; ends do not meet a post. | s50 t180/28 (x≈700–895, y≈255–300) | low |
| 6 | Thin pole with foot plate under the east cantilever | A single slender element hangs below the cantilever edge with no visible support; identity unclear (swing hanger, light or column). | s50 t135/28 (x≈1085, y≈880–920); s50 t90/28 (x≈1290, y≈890–930) | medium (uncertain) |
| 7 | Upper-storey north-west end | Dark tall wall stub rises above the roof level at the far end, not covered by cage, with a dark leftover block. | s50 t225/28 (top-left, x≈950–1040, y≈60–120) | medium (uncertain) |
| 8 | Roof-edge small boxes (north-east corner) | Two small grey boxes stuck to the roof edge with no clear purpose. | s50 t270/28 (x≈1585–1640, y≈140–240) | low (uncertain) |
| 9 | Ground-floor south elevation window pattern | In the upper perforation row, two positions are missing (gap between the 4th-from-right and right windows), breaking the rhythm. | s50 t0/28 (row y≈757, x≈1515–1575) | low |
| 10 | Net cage at 1:500 | Net disappears; only two amber strand lines remain, a detail mismatch with the 1:50 net. | s500 t45/28 (orange lines x≈540–1640, y≈60–580) | low |
| 11 | Net cage at 1:200 | Net drawn as sparse single lines, reads as wires. | s200 t45/28 (roof, x≈560–1200, y≈60–300) | low |
| 12 | Wall joints on the continuous east/west ground-floor walls | Visible seams (grey lines) across continuous wall faces at the recessed bay. | s50 t0/28 (x≈603, y≈830–960); s50 t135/28 (east wall x≈1130–1380) | low |
| 13 | Terrace/lower roof railing at NE (turn 45 t70 top) | Railing reads as a thin dark stripe; cannot judge height from above. | s50 t45/70 (x≈1210–1500, y≈880–1000) | low (uncertain) |

Summary: the house massing and cage read clearly. The main sloppiness is the site plinth (1), the water surface (2), cage foot and cord detail (3, 4), and the unexplained elements under and beside the cantilever and at the north-west end (6, 7, uncertain). Nothing in the 1:50 views shows a stair without a floor, a window that cuts a wall junction, or a cantilever with no visible support, but this audit did not check those with solid-level tests.
