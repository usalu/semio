# Demand System Losses Radiator And Person

## Scene

`Beat2_UebergabeVerteilungSpeicherung` — plant house with Speicherung $e_s$ readout.

## Bug

- Radiator sat at `RAD_X = -5.45` mid-room (elevation cast), not under the left window.
- Upstairs person faced right (default), away from the radiator / radiation stream.

## Fix

- Front cast `shared-radiator-front-winter` under the left sill (`room["x_l"] + inset`), scaled to fit.
- `_stand(..., mirror=True)` so the occupant faces the heater.
- Pipe / ripple anchors follow the new `rad_x`.

## Tests

`♨️system-losses/🧪️tests/♨️radiator-person/`
