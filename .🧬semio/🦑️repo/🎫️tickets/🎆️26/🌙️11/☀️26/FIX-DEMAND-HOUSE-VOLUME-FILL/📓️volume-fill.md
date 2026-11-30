# Demand House Volume Fill Fit

## Scene

`Beat2_Verlustseite` volume clause — teal fill for Luftvolumen $V$ inside the section house
(`vol = H["air"].copy()…`).

## Bug

`_home` built the air polygon from **outer** corners with a fixed `0.08` inset.
At scale `0.9`, wall thickness is `0.18 · 0.9 = 0.162`, so the fill was wider than the
interior cavity: bleed through left window openings / past the wall line, empty look against
the solid right wall, and a roof peak that did not sit on the underside.

## Fix

Air vertices now follow `house_section` inner faces:

- floor: `(hs["x_l"] + pad, hs["y_f"] + pad)` … `(hs["x_r"] - pad, …)`
- eaves under roof: `roof_wall_tops` left/right inner points
- ridge: `roof_peak` dropped by the roof thickness `0.14 · scale` (+ pad)

`pad = 0.02 · scale` keeps a hairline clear of the material.

## Tests

`🔁️recap/🧪️tests/🏠️volume-fill/` — source contract + numpy cavity oracle.
