# Incomplete Or Irrelevant Kühlung Scenes After Solar

## What the viewer saw

After `Beat1_SolarIrradiance` (Direkte Sonnenstrahlung), Cooling_04 cut three mid-beat
heating excerpts:

1. `Beat2_BestrahlungUndFlaeche` `a`→`ff` — opens with winter `I_s` still on screen
2. `Beat5_Verschattung` `unshaded`→`reduced` — mid-beat cut, no section intro
3. `Beat3_GWert` `split`→`gval` — mid-beat cut

Then `Beat5_SolarCoolingLoad` crashed mid-factor walkthrough on undefined `win_mid_y`.

## Decision

- **Delete** the three heating mid-excerpts from Cooling_04 (irrelevant winter context + incomplete cuts).
- **Keep** cooling-native `Beat1_SolarIrradiance` (`I_{s,max}`) and `Beat5_SolarCoolingLoad` (full `Q̇_S` equation).
- **Complete** Beat5 by placing `g_⊥` with the other factor readouts (no `win_mid_y`).

Heating still owns the full solar-gains beats for the heating video.
