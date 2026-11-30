# Rational Kühlung Solar Pacing

## Cause
Beat1 ran the full day-path + equation under one `chart` caption, then only `min_wait`.
Beat5 flashed A → F_F → F_C → g → I under one `result` caption in ~7 s.

## Fix
- Beat1: sun-path duration follows the `chart` reading hold; separate `imax` caption for the equation; 1 s settle.
- Beat5: one caption + `hold_for` per factor (`area`, `ff`, `fc`, `g`, `irr`, `result`, `meaning`); slower factor plays; 1 s settle.
