# Demand Norm Thermometers Outside House

## Scene

`Beat2_Normheizlast` — design-day θ_i / θ_e thermometers beside the heated house.

## Bug

`th_i` sat at `bottom_right − 0.38` (inside the wall) and `th_e` at `+ 0.38`
(flush outside), so the red thermometer collided with the right wall line.

## Fix

- House centre shifted left (`-1.9` → **`-2.55`**) to free the right margin.
- Both bulbs outside the wall: `wall_r + 0.72` (θ_i) and `wall_r + 1.38` (θ_e).
- Δθ guides, span and readout column follow the new thermometer x positions.

## Tests

`⚡️demand-power/🧪️tests/🌡️norm-thermos/`
