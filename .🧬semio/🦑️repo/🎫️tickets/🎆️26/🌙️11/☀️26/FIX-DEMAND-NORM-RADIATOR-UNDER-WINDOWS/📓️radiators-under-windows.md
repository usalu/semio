# Demand Norm Radiators Under Windows

## Scene

`Beat2_Normheizlast` — heated house with transmission / ventilation heat-loss paths.

## Bug

Radiators used elevation cast `shared-radiator-winter` anchored deep into each storey
(`bl[0] + 0.15·scale + 0.1 + 0.65·metre`), so the panels sat mid-room beside the window
openings instead of under the sills.

## Fix

- One radiator per window (`hs["windows"]`), feet on the storey floor below that sill.
- Front cast `shared-radiator-front-winter` so the panel reads as a heater under the opening.
- Scale capped so the top stays under the sill; x flush to the inner left wall (`hs["x_l"]`).
- Window heat paths start at the radiator top, rise past the sill, then leave through the glass.

## Tests

`⚡️demand-power/🧪️tests/♨️radiators-under-windows/`
