# Demand Monthly Chart Bars Inside Axes

## Scene

`Beat2_Monatsbilanz` — white L-axes with monthly $Q_l$ / $Q_g$ half-bars.

## Bug

Half-bars were centred on $(i+0.5)/12$ with $\pm$ `SUB_DX`, so January’s $Q_l$ and December’s $Q_g$ sat on (and visually past) the axis ends. Loss bars at fraction $1.0$ also filled the full `CHART_H`, so strokes read as taller than the y-axis.

## Fix

- `CHART_BAR_INSET` + `_month_center_fx`: compress month centres so every half-bar edge stays inside $[0, W]$.
- `CHART_Y_SCALE = 0.90`: bar heights leave headroom under the y-axis tip.
- Month letter ticks follow the same centres.
