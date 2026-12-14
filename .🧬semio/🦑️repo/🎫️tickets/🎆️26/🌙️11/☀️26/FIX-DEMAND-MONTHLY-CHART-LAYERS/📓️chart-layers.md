# Demand Monthly Chart Layer Overlaps

## Scene

`Beat2_Monatsbilanz` late beats (`rest` → `ungenutzt` → `jahr`).

## Bugs

1. **Ungenutzt** recoloured the whole yellow $Q_g$ column teal while green $\eta\cdot Q_g$ stayed on top → double paint.
2. **Jahr** spawned a third teal layer (`chunks`) on the same unused tops.
3. **Sommer** zone used raw $0\ldots1$ axis fractions, so the teal band missed the inset bars and looked like a floating outline.
4. Red $Q_h$ and green usable shares lacked explicit z-order on the sink column.

## Fix

- Fade out $Q_g$, draw unused only on $\eta Q_g \rightarrow Q_g$.
- Reuse those unused cells for the winter-credit flight (no duplicate).
- Align summer zone to inset month edges and `CHART_Y_SCALE`.
- `z_index`: sink < usable < rest.
