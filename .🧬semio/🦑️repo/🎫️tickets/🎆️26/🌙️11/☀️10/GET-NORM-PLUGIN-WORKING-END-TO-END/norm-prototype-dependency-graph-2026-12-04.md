# Norm prototype dependency graph

The admitted build `w41TCyn` generated a five-root Wasip2 prototype unit graph with 1,829 distinct units. The following counts are reachability from the actual Cargo roots. A build script, a target library and a host library can be separate units.

| Root | Reachable units |
| --- | ---: |
| Norm | 853 |
| Energy | 795 |
| Eurocode | 1,112 |
| Materials | 970 |
| Structural | 1,096 |
| Union | 1,829 |
| Shared by every root | 748 |
| Reachable from a single root | 1,078 |

The five independent closures have 4,826 unit appearances. A cohort plan can share 2,997 of those appearances in its graph. This measures plan reuse opportunity. It does not account for already warm cache entries or imply a wall-clock savings estimate.

Energy reaches the stdio contract assembly through DIN 18599, the Semio table model, the Semio base and the stdio contract. The observed graph has other paths through table members, mutation families and value models. Removing the single table-model-to-base edge theoretically leaves all 795 units reachable. Blocking every incoming path to the stdio base removes only 13 units. The graph suggests keeping one source plan for the shared Norm roots, and measuring compile time and peak RSS before drawing a new interface around the table contract. The link-facing design should keep its typed inputs and verify the resulting route and descriptor receipts. No dependency or profile policy was changed.
