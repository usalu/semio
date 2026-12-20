# Unknown Footprint Grant Schema

The retained m07 Grant schema allowed footprintUnknown only as true and required observedMegabytes to be null when present. Both current authored and embedded schemas had lost that property and conditional, although the capacity implementations and existing tests still used it. Before repair the independent Ajv fixture rejected a valid unknown-footprint grant.

Restored the property and conditional in both schemas without replacing their later contents. The authored and embedded Grant definitions now match. The project TypeScript validator and Ajv agree on four language-independent cases, including rejection of a false marker and an observed value alongside the marker. A repository fixture test was added; its Bun suite, native Rust validator and fresh readiness run remain pending. Blocker g1-m12-1084 remains open.
