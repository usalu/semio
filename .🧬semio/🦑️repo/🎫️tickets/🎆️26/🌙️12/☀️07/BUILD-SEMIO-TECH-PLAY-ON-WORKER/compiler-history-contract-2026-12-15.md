# Compiler History Contract

Replica restored the older learned-peaks implementation and schema, removing the `currentObservationShapeV1` export and pressure-aware observation fields required by admission. Restored both files to the matching validated snapshot version, including charged peak and pressure discrimination. The Rust admission producer is byte-identical to that snapshot and continues to report resident and charged samples.

Focused Bun run `20261216T070359839Z-27237-lefon8` passed the pressure corpus and independent Python oracle (1 test, 9 assertions).
