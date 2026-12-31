# Kühlung Thermal-Mass Vacuum Flash

## Problem

`Cooling_03_TransmissionHumidity` excerpts `Beat6_ThermischeMasse` with clauses `day`→`lag`.
The `day` clause began by fading out the previous `room` setup, including the vacuum cleaner
(Staubsauger / Saubermaschine). That teardown leaked into the Kühlung cut for ~0.6 s.

## Cause

```
hold_for(..., "room")
swap_caption(..., "day")   # day mark starts here
FadeOut(tiles, vac, ...)   # still inside day → visible in Kühlung excerpt
```

## Fix

Move the vacuum / room teardown to after `hold_for("room")` and before `swap_caption("day")`,
so the Kühlung excerpt opens on the day chart without the vacuum.

Heating's `store`→`room` excerpt is unchanged: vacuum stays in the kWh analogy.
