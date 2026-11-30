# Demand Rechenbeispiel Ground Line

## Scene

`Beat3_Rechenbeispiel` — Gaskessel / Wärmepumpe panels via `_plant_panel`.

## Bug

`_ground(..., G3)` used the inner floor line, so the red grade cut through both houses.

## Fix

- `ground_y = hs["floor"].get_bottom()[1]` in `_plant_panel`.
- Outdoor plant / buried pipes keyed off that grade.
- Same underside alignment in `Beat4_Referenzgebaeude`.

## Tests

`🟫rechen-ground/`
