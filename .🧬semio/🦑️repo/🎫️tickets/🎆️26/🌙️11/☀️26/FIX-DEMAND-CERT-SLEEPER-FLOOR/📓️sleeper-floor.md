# Demand Certificate Sleeper On Floor

## Scene

Verbrauchsausweis house — upstairs `demand-certificate-sleeper`.

## Bug

`_stand(..., storey=1)` anchored at mid-slab (`bottom_left + storey_h`), and the
sleeping-person cast origin is not the mattress underside, so the bed floated
above the upper floor line.

## Fix

- Upper storeys use `level_1.get_top()` as the walking surface.
- Snap the cast so `get_bottom()` lands on that floor line.

## Tests

`🛏️sleeper-floor/`
