# Demand Klimadaten Remove Sky Annotation Box

## Scene

`Beat3_Klimadaten._orientation` — Süd vs Nord, caption about south windows counting more.

## Bug

`cloud_glyph(marker, …)` drew a **white annotation plate** (label frame) to the north of the house. Diffuse `sun_rays` were anchored on that plate, so two yellow lines ran into the empty box.

## Fix

- Use `weather_cloud` (puffy discs) for the sky glyph.
- Aim diffuse rays at `glass_n["outer"]` (north sash), not the south upper window.
