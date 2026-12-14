# Heating Anlagenverluste Formula Collision

## Scene

`AnlagenVerluste` in `🔥️heating/🎬️clip/🧮️calculation` — sum panel under the plant house and stacked bar.

## Bug

`content_clear` + mid-band park used push-down then push-up. A tall size-40
panel could not fit the strip, so the final push-up re-entered the cellar and
bar floor.

## Fix

Measure the free band from cellar/material bottom and bar floor down to above
`SAFE_BOTTOM`; scale the panel into that band; park once at the band centre;
size 34.

## Tests

`test_anlagen_formula_clears_house_and_caption` in the calculation `🧪️tests` folder.
