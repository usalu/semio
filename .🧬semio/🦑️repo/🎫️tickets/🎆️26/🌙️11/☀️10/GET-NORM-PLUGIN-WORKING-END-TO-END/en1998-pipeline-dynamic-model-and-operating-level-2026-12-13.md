# EN 1998-4 Pipeline Dynamic Model and Minimum Operating Level

C98-49 / ST-28 reviews an identified dynamic model separately for stiffness, damping, mass properties and degrees of freedom. It records applicability and representation for foundation flexibility, fluid mass, support dynamics, attachment types, and joints. An exclusion requires a written rationale for the individual factor. Each row describes the assessment of the identified model revision. [EN 1998-4:2006 §5.4.1(1)P](https://gaprojekt.com/wp-content/uploads/2021/11/Eurocode-8-Design-of-structures-for-earthquake-resistance.pdf#page=513)

C98-50 / ST-29 records whether supply is maintained at the system level for the relevant seismic action. It separately verifies global deformation against 1.5 times yield deformation and displays the documented findings for buckling and the operating range of active equipment. The boundary passes at equality. A result just above the stated limit fails. The acceptance of global deformation depends on the buckling and active equipment conditions, and the system-supply assessment stays independent. [EN 1998-4:2006 §5.2.1(1)P and (2)](https://phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=36)

In the bilingual overview the operating-level case precedes movement, model and analysis checks. The model review appears before the seismic analysis methods. Mounted scenarios cover independent model findings and a missing then documented exclusion reason, plus independent system-supply damage at the global deformation boundary. The native overview law now asserts the real section adjacency after the Part 4 catalogue split.

| Verification | Result | Receipt |
| --- | --- | --- |
| Dynamic model independent SQLite | 15 cases passed | `20261213T092223556Z-40841-13tn8i` |
| Dynamic model exact isolated Rust | 15 cases passed | `20261213T092443397Z-42807-n2ybd7` |
| Minimum operating level independent SQLite | 15 cases passed | `20261213T092812109Z-47133-hz6dv7` |
| Minimum operating level exact isolated Rust | 15 cases and three finite-domain probes passed | `20261213T092923151Z-48145-z7v2if` |
| Input schema parity | Two passed | `20261213T092854701Z-47728-u0c8yr` |
| Stock trace parity | All 15 families, EN 1998 at 104 rows | `20261213T092854701Z-47729-3mzlsy` |

The isolated evaluators produce the evidence and numeric rows through the authored calculation owner with surrounding framework types substituted. Native editor and mounted workflows still need execution. The broad local test at this checkpoint encountered 18 DIN EN 16798 SQLite comparisons during concurrent schema work for Method 2 level 1. It reported no other failures.
