# Demand Bridge Dots Linger

## Scene

`Beat2_Verlustseite`, Wärmebrücken → stack → Lüftung → $Q_l$ summary.

Orange `Dot`s mark thermal-bridge spots on the house, then morph into the
Wärmebrücken stack bar (`demand.recap.loss.bridge-dots-into-stack-bar`).

## Bug

Dots are introduced with `LaggedStart(*[GrowFromCenter(d) for d in dots])`, so each
`Dot` is a **top-level** scene mobject. The morph removes the parent `VGroup`
(`source=dots`) but leaves those individual Dots on the scene — they stay through
ventilation and the $Q_l = Q_T + Q_V$ summary.

## Fix

Right after the morph play:

```python
self.remove(*dots, dots)
```

## Tests

`🔁️recap/🧪️tests/🟠bridge-dots/`
