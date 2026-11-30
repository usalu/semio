# Demand Bilanzgrenzen Ground Line

## Scene

`Beat1_DreiBilanzgrenzen` — house with Raum / Nutzenergie $Q_h$ ring.

## Bug

`_ground(..., G)` used the inner floor line (`bottom_left` / top of the slab), so the red
grade with hatches sat through the white floor instead of under it.

## Fix

- `ground_y = hs["floor"].get_bottom()[1]` — outer underside of the slab.
- Ground, annex foot, derrick and plant sit on `ground_y`.
- Buried pipe / meter depth measured from that grade.

## Tests

`test_beat1_grounds_on_floor_underside` under primary-energy tests.
