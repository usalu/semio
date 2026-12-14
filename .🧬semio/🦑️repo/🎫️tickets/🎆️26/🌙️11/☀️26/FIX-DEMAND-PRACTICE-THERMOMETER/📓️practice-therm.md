# Demand Practice Thermometer Scale

## Scene

`Beat1` — Warum Rechnung und Abrechnung auseinanderlaufen.

## Bug

Thermometer used `th_h = 0.85` floating at `y_mid + 0.28`, filling most of the upper storey.

## Fix

- `th_h = 0.34` on `level_1` deck top (height-scaled glyph proportions).
- Tick / readout follow the scaled stem geometry.

## Tests

`🌡️practice-therm/`
