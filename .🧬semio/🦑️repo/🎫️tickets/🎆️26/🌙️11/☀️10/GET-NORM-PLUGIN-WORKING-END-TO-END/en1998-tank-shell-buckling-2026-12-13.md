# EN 1998-4 steel tank shell buckling

13 December 2026 at 08:05 UTC.

C98-39 / ST-18 adds a bilingual section assessment under Silos, tanks and pipelines. It takes the source identifying the assessed cylindrical steel shell, local geometry, steel properties and the two seismic pressure and demand combinations. A.62–A.68 use minimum interior pressure and the specified fabrication class. A.69 separately uses maximum pressure and the material yield strength, with the 250 MPa constant converted to pascals. The case returns both results separately and reports unverified evidence where an input basis or formula domain is unmet. At the hoop yield boundary it reports the zero compression capacity and verdict without dividing by zero.

The case covers one documented cross-section. The base and other governing sections need their own assessments. [EN 1998-4:2006 Annex A.10.2–A.10.3, source pages 77–79](https://phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=77)

| Verification | Result | Receipt |
| --- | --- | --- |
| Neutral fixture and independent SQLite evaluation | 15 cases and both limits | `20261213T080502640Z-58948-5yh1xc` |
| Exact Rust evaluator body and numerical kernel with local report interfaces | 15 cases, two basis probes, four source root syntax checks | `20261213T080502660Z-58947-2hvijw` |
| Authored schema and native input registration parity | Two tests passed | `20261213T080640156Z-61197-om0zot` |
| Stock trace verification | All 15 families, EN 1998 at 93 rows | `20261213T080526037Z-59735-byilws` |
| Six-file local suite | 112 passed, 2,766 assertions, 57 hosted cases skipped | `20261213T080438110Z-58526-ew8vqs` |

An integrated Rust editor law and a bilingual mounted browser scenario are authored. Their execution is still required. The current immutable Play cut precedes C98-39. The ticket retains the cumulative source delta against that cut as recovery input if the replica replays older bytes.
