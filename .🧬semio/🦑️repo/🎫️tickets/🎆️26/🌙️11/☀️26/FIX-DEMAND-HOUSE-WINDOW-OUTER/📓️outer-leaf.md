# Demand House Windows Outer Leaf

## Scope

Fifth curriculum video (`📊️demand`) — same outer-leaf casement treatment as
heating / cooling / ventilation overview houses.

## Changes

- Wrap every `house_section(...)` with `detail_house_windows(...)`.
- Aim `sun_rays` and air/loss tracks at `window["outer"]` instead of wall centreline `x`.
- Regulations north window: `emphasize_casement` + append to `hs["windows"]`.

## Tests

`🪟outer-leaf/` under regulations tests.
