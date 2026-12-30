
## Graph edge weight precision

Graph edges previously formatted adjacency weight to one decimal place, so distinct authored values could appear equal or materially different (for example 0.04 appeared as 0.0). Edge labels now display the shortest round-tripping stored floating-point value, using the locale's decimal separator, without modifying adjacency data or graph actions.

The schema-backed neutral fixture includes nearby fractional values and both locales. Independent Ajv and Intl.NumberFormat verification passed 1 Bun test / 11 assertions. A Rust projection test consumes the same fixture; rustfmt parsed the source. Native execution and integrated graph rendering remain pending.
