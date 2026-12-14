# Envelope Stroke Follows House White Shape

## Problem

In `Beat1_LastZuerstSenken` (Sommerstrategie), the red thermal-envelope stroke
was built with hand offsets (`off = 0.09`, `0.26 * 0.8 + off`) from wall-top
corners. That pushed the path past the white roof eaves and off the walls.

## Fix

1. `house_section` now exposes `outer` — the white silhouette corners from floor
   bottom → left wall top → left eave → peak → right eave → right wall top →
   floor bottom — plus `eave_left` / `eave_right`.
2. Beat1 draws `set_points_as_corners(hs["outer"])` with no extra offset.

## Validation

- Outer x-range equals the roof eaves exactly.
- Unit tests forbid the old offset construction and assert eave/floor corners.

## Files

- `🏗️authoring/🎨️visuals/🐍️.py` — `house_section.outer`
- `❄️cooling/🎬️clip/🌤️summer-strategy/🐍️.py` — Beat1 envelope
- `❄️cooling/🎬️clip/🌤️summer-strategy/🧪️tests/…`
