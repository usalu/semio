# Compile Units Pressure Repair

`🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units/🟦️.ts` now computes pressure through `reduceHostSampleV1` and the authored host capacity policy. It keeps the existing raw available-memory value and lightweight Darwin probes.

`🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units/🧪️tests/🟦️.ts` adds fake Darwin counters for normal, warning and critical pressure. The existing suite retains its Python oracle for compile planning. No test run was started in this lane; the parent owns scheduler launches.
