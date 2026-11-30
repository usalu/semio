# AnlagenVerluste House And Bar Too High

## Problem
Plant house and stacked bar sat under the title chip; `Endenergie` overlapped the heading. Prior lift (`_HOUSE_DY = 1.20`, bar height 3.5, `BASE.y = 0.10`) cleared the sum formula below but crowded the title.

## Fix
- `_HOUSE_DY = 0.25` (roof ≈ 2.65; ~44 px under title chip)
- `_BAR_BASE_Y = -0.75`, `_BAR_H = 2.50` (bar top ≈ 1.75, under `SAFE_TOP`)
- `rows_y = [-0.45, 0.10, 0.65, 1.20, 1.75, 2.20]` — fixed 0.55 spacing so name/formula pairs do not collide
- Sum panel still parks in the free band under cellar / bar floor via existing scale-to-band logic

## Tests
`test_anlagen_formula_clears_house_and_caption` — source needles + language-agnostic band / title clearance.

## Preview
`videos/preview/de/speaker/s/67/v/AnlagenVerluste.mp4`
