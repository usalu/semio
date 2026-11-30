# Use Fundamentals Raffstore Glyph

## Problem

The orange “shader” in Sonnenschutz / Solare Kühllast was not the Raffstore from
the Physical Fundamentals sun-protection beat:

- Heating `Beat5_Verschattung` dropped the wall-inclusive staffage cast
  `shared-blind-lowered-mirrored` (orange wall chunks + sparse guide).
- Cooling `Beat5_SolarCoolingLoad` drew five hand-made `Line` slats for $F_C$.

## Fix

1. Lift the fundamentals Raffstore into shared visuals as `raffstore_glyph`
   (teal head box + tilted orange lamellae, ray-facing `slats`).
2. Fundamentals `_blind` delegates to that glyph.
3. Heating Verschattung drops `raffstore_glyph` outside the glass and keeps the
   existing lamella hit / bounce ray logic on `slats`.
4. Cooling $F_C$ drops the same glyph with a Raffstore label.

## Validation

Unit tests assert both scenes call `raffstore_glyph`, forbid the old Line/staffage
paths, and construct a 14-lamella glyph.

## Files

- `🏗️authoring/🎨️visuals/🐍️.py` — `raffstore_glyph`
- `🧲️physics/🎬️clip/🧲️fundamentals/🐍️.py` — `_blind` wrapper
- `🔥️heating/🎬️clip/☀️solar-gains/🐍️.py` — Beat5 Raffstore
- `❄️cooling/🎬️clip/☀️solar-radiation/🐍️.py` — Beat5 $F_C$
- matching `🧪️tests` / `🔣️.cases.json`
