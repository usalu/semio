# Energy authored price presence

The Results view schema and set-view mutation schema now carry a bounded eight-bit `pricePresence` mask in the same tariff order as `CostBasis`. Blank input clears its bit and stores zero; entering zero sets its bit and remains visible as “0”; a positive decimal sets its bit. The existing decimal-comma input/output handling and finite, nonnegative validation are retained, and masks outside 0–255 are refused.

The report's actual price and export-revenue consumers now use presence rather than `> 0`, and build `CostBasis` from all eight values and their true presence bits. Thus an explicitly free grid import is priced at zero, while a blank grid price remains unavailable. Authored zero demand, fixed, export and other carrier rates are likewise retained as present. Kept snapshots and parametric journals are not changed; basis-aware comparisons remain suppressed.

A neutral fixture covers blank, zero, decimal comma and invalid input for every field. Ajv validated the config and set-view schemas, mask bounds and an independent input parser in run 20270101T061330237Z-62672-l97b7m. Native laws were added for all eight fields, the set-view inverse law and an actual ledger's free-versus-unpriced comparison; they remain uncompiled and unrun. Rust grammar passed run 20270101T061554989Z-79185-4inggp and test-inclusive source admission passed run 20270101T061603860Z-80158-uwpr1c. Native admission remained blocked by negative memory headroom and the host disk hard gate.

This changes the current schema without a migration or compatibility layer. Completing durable basis comparisons still requires persisting the typed basis with each kept/parametric result, testing save/load and compatible/mismatched currencies and tariffs, and native execution.
