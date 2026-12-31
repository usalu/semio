# AnlagenVerluste Formula Size

## Scene

`AnlagenVerluste` in heating calculation clip — sum panel under the plant house and stacked bar.

## Issue

After the house/bar were lowered for title clearance, the free band under the
cellar forced the size-34 panel to scale to the full band height (~0.47).
Raising `size` alone did not make the formula look larger.

## Fix

Keep band park (scale into free strip, park once at centre). Widen the band
slightly and bump typesetting size:

- `size` 34 → 37
- cellar/bar gap above panel 0.30 → 0.26
- band floor `SAFE_BOTTOM + 0.36` → `SAFE_BOTTOM + 0.32`

Measured visual height ~+17% while retaining ~0.26 clearance to the house
bottom and ~0.98 to the bar floor; size 40 stays forbidden.

## Tests

`test_anlagen_formula_clears_house_and_caption` plus cases in calculation tests.
