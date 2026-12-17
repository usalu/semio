# Typed clipboard and overlap review

The native packet carries values by type, including error and formula values, while plain text uses the same parser as typed entry. Array packet bounds are checked against the capped decoded cell count before the per-cell overlap set is populated.

One untested behavior remains: paste creates incoming array formulas before it processes existing target array groups. Therefore an incoming array targeting an already occupied complete array group reaches creation overlap refusal before complete-group replacement. The current native array clipboard fixture relocates to an empty target, so it does not cover this case.
