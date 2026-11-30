# Demand Monthly Chart Clears Formula

## Scene

`Beat2_Monatsbilanz` — month chart with $Q_{h,a}$ formula panel.

## Layout

Raised the chart so month labels clear the formula band:

- `CHART_ORIGIN.y` −1.28 → **−0.95**
- `CHART_H` 2.80 → **2.55**
- `LEGEND_Y` 1.82 → **1.88**
- month `y_offset` −0.24 → **−0.28**
- annual stack bar base uses `CHART_ORIGIN[1]`

## Pacing

Lengthened abrupt Beat2 plays with `rate_func=smooth` (intro, cues, surplus flight 2.6 s, formula/rings 1.5–1.8 s).

## Tests

`⚖️regulations/🧪️tests/📅monthly-chart/`
