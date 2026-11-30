# Cooling House Outer-Leaf Casements

## Problem

Kühlung overview houses must show the same detailed outer-leaf casements as the
improved heating videos: sash flush to the exterior wall face, sill/head rails,
and double glazing cuts — not a thin cyan slab in the middle of the opening.

`house_section` already builds `window_glyph(..., wall=t, inward=1)` plus one
`emphasize_casement` pass. At overview scales (`0.78`–`0.8`) that pass still
reads weak: joinery strokes stay near the glyph defaults and cyan fill looks
like a flat pane. Heating convection / calculation re-emphasize after
`house_section`, which is why those houses read more clearly.

## Fix

1. Strengthen `emphasize_casement` for thin overview walls (`wall < 0.22`):
   absolute sash / glazing / joinery stroke floors and a slightly denser fill
   so one pass (inside `house_section`) is enough.
2. Raise `window_group` z-index in `house_section` so casements paint above the
   section material.
3. Re-emphasize every Kühlung `house_section` consumer (summer strategy, solar
   radiation, transmission-humidity, heating-comparison, internal-gains) the
   same way heating does.
4. Language-agnostic tests: sash min-x = house outer leaf, joinery count, and
   source requires `emphasize_casement` after the house build.

## Validation

- Shared visuals house/room outer-leaf tests still pass.
- Cooling summer-strategy + heating-comparison window tests assert outer flush
  and emphasize calls.
- Third-party check: Manim vertex span equals `wall * 0.85` (thin) / pane cap
  (thick) from the existing solar-gains paneCap cases.
