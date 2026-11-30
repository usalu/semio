# Demand Season Gap Morph Smooth

## Scene

`Beat4_WinterUndSommer` — winter $Q_h$ gap becomes summer $Q_c$ surplus.

## Bug

`FadeOut` on an `always_redraw` gap does not clear it. The winter gap stayed visible
and snapped through a 2.6 s season morph (big → small, sudden).

## Fix

- One live gap stays on scene from January through July.
- Season pan morph **4.2 s** (`smooth`); climate **2.8 s**.
- July surplus only fades in the $Q_c$ label.
- Teardown uses `self.remove(gap_live)`.

## Tests

`🔁️recap/🧪️tests/🌡️season-gap/`
