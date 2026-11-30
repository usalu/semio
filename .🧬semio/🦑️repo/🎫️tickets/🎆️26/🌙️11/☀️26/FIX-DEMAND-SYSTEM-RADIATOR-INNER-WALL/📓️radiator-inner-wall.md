# Anlagenkette Radiator Inside Wall

## Scene
`_plant()` in `♨️system-losses` — used by Beat2 and Beat4 (`Die Anlagenkette: von Nutzenergie zu Endenergie`).

## Bug
- Front cast anchored at `x_l + 0.32·unit` so the panel’s left half sat inside the cut wall (`rad.get_left() < x_l`).
- Static `staffage(...)` on the thermostat clip dropped the valve motion.

## Fix
- Cast `shared-radiator-thermostat-front` via `staffage_motion(..., rate=0.35, loop=True)`.
- Seat on the inner face: `gap = 0.28·unit`, then nudge so `get_left() ≥ x_l + gap`.
- Visual xmin clears `room["x_l"]` (wall ends at `x_l`).

## Tests
`♨️system-losses/🧪️tests/♨️radiator-person/`
