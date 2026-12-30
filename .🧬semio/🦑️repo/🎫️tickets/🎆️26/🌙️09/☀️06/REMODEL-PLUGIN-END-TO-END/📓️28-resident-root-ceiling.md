# Resident root optional ceiling

`residentRootReservationV1` passed the optional `maximumPhaseMegabytes` directly into `Math.min`, so an actually measured resident class returned `NaN` when that field was absent. It now uses `maximumPhaseMegabytes ?? Infinity`, matching the existing phase estimator's optional-cap rule. An observed finite measurement and prior still determine the reservation; explicitly configured ceilings keep their existing behavior. `fallbackCeilingMegabytes` is the separate unmeasured/undeclared class fallback, not the measured phase ceiling.

A neutral JSON fixture validated with Ajv and checked against independent SQLite arithmetic was red on `NaN` and now passes 1/1 with absent, lower and higher explicit caps plus an unmeasured prior. A broader existing table-oracle test could not initialize because this checkout lacks its locked test Python; no dependency provisioning, memory reservation or build was run.
