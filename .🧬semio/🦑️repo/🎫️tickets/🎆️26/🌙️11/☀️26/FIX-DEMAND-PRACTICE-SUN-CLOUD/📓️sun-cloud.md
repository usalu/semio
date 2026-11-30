# Demand Practice Weather Cloud Over Sun

## Scene

`Beat1` — Wolken mindern die Sonnengewinne.

## Bug

The overcast prop used `cloud_glyph` — an **annotation frame** (`window_frame`) —
filled `P_DEEP_DARK`, so a black rectangle sat on the sun.

## Fix

- Add `weather_cloud`: puffy overlapping discs for sky weather.
- Practice Beat1 covers the sun with that glyph (white fill).

## Tests

`☁️sun-cloud/`
