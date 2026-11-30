# Rechenbeispiel Formula vs Kind Labels

## Scene
`Beat3_Rechenbeispiel` — «Ein Gebäude, zwei Anlagen» in `🏭️primary-energy`.

## Bug
Under-bar labels Nutzenergie / Endenergie / Primärenergie sat at `G3 - 0.67` (≈ −1.42).
The bottom `math_panel` (`Q_E · f_P = Q_P`) had its box top at ≈ −1.36, so the digits
drew through those labels.

## Fix
- Hang kinds under the grade: `ground_y - 0.42`.
- `math_panel(..., edge_buff=1.55)` and nudge the panel down if it still clips kinds.
- Fade out all kind labels before creating the formula box on `effizienz`.

## Tests
`🏭️primary-energy/🧪️tests/🟫rechen-formula-kinds/`
