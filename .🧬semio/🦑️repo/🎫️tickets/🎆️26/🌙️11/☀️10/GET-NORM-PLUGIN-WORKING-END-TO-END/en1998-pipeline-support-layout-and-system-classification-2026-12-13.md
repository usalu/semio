# EN 1998-4 Pipeline Support Layout and System Classification

C98-51 / ST-30 checks the strain and selected equipment force and moment components under an identified support arrangement. Each value is compared against the corresponding limit documented by the facility owner or manufacturer. Piping and equipment authorities have separate inputs. A selected equipment component with incomplete demand or limit evidence remains unverified. A zero limit remains a real limit, and equality passes. The report identifies the declared scope of each equipment check and leaves other load cases and components outside that assessment. [EN 1998-4:2006 §5.1(2)](https://www.phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=36)

C98-52 / ST-31 asks whether seismic behavior is independent of other lines and whether failure affects only the line's own required functions. An affirmative answer to both gives the single-line classification. A redundant network classification requires separate documented alternative supply for the assessed failure. Conflicting classification evidence remains unresolved, and linked or wider system effects without demonstrated redundancy receive a network review outcome. The qualification is an assessment of the identified system boundary. [EN 1998-4:2006 §5.1(4)P–(5)P](https://www.phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=36)

Both cases open directly from the bilingual above-ground pipeline overview. System classification appears first to establish scope before the minimum operating level and downstream calculations. The mounted scenarios cover a manufacturer force limit with moment outside the recorded scope, then an unresolved network case followed by a documented alternate supply.

| Verification | Result | Receipt |
| --- | --- | --- |
| Support layout independent SQLite | 16 cases passed | `20261213T093554175Z-54003-ce713s` |
| Support layout exact isolated Rust | 16 cases and three finite-domain probes passed | `20261213T093857191Z-57202-mnlgnb` |
| System classification independent SQLite | 15 cases passed | `20261213T094055208Z-58716-trmgi2` |
| System classification exact isolated Rust | 15 cases passed | `20261213T094314842Z-60513-ceqoo4` |
| Input schema parity | Two passed | `20261213T094254103Z-60195-zura09` |
| Stock trace parity | All 15 families, EN 1998 at 106 rows | `20261213T094254081Z-60194-x1np6g` |
| Six-file local verification | 114 passed, 2,828 assertions, 57 hosted cases skipped | `20261213T094358838Z-61168-6idk0m` |

Both evaluator witnesses substituted the surrounding framework data types. The integrated case tests and bilingual hosted tests are authored and still require execution.
