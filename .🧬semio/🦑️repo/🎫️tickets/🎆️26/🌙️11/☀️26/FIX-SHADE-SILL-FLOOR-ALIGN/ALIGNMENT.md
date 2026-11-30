# Align Shading Window Sill To Floor

## Problem

In `Beat5_Verschattung` (Sonnenschutz und Verschattung), the bottom wall host
(parapet / sill masonry) read as floating above the floor: a dark notch under
the outer leaf where the floor slab did not meet the parapet the way the
ceiling meets the lintel.

## Cause

The facade built the sill from `wall_bottom` downward with a fixed height, then
derived `floor_y` from `sill.get_bottom()`. That is easy to drift from the
`room_section` / ventilation `brust` pattern, where **floor level is the datum**
and the parapet rises from `floor_y` up to the window opening.

## Fix

In `🔥️heating/🎬️clip/☀️solar-gains/🐍️.py` (`Beat5_Verschattung`):

1. Set `floor_y` / `ceiling_y` first (`-1.40` / `2.10`).
2. Build the parapet with `height=wall_bottom - floor_y`, centered on
   `(floor_y + wall_bottom) / 2` — bottom flush with the floor surface.
3. Keep the floor slab at `floor_y - t / 2` with `slab_left = glass_out` so the
   slab runs under the outer leaf (same family as `room_section`).

## Validation

- Unit tests: parapet bottom equals floor top; floor left ≤ sill left; matched
  against `room_section` `wall_lo` / `y_f`.
- Probe render: sill bottom row and floor row share the under-sill column with
  full-width floor fill (`FLUSH ok`).

## Files

- `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/☀️solar-gains/🐍️.py`
- `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/☀️solar-gains/🧪️tests/🐍️.py`
- `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/☀️solar-gains/🧪️tests/🔣️.cases.json`
