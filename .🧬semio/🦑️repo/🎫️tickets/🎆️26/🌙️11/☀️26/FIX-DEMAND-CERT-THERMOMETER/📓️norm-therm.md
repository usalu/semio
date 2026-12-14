# Demand Certificate Thermometer Scale

## Scene

Norm-Randbedingungen house beside Bedarfsausweis.

## Bug

- Thermometer `height=0.55` filled most of the ground-floor storey.
- Fixed tube width 0.2 / bulb 0.15 made short thermometers look like a fat capsule.

## Fix

- Glyph tube/bulb scale with `height` (default 1.6 keeps 0.2 / 0.15).
- Stem sits above the bulb.
- Certificate scene uses `th_h = 0.32` near the floor.

## Tests

`🌡️norm-therm/`
