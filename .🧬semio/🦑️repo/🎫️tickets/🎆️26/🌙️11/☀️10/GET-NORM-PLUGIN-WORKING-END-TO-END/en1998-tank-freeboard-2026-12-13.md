# EN 1998-4 tank freeboard and sloshing protection

13 December 2026, 07:57 UTC.

[EN 1998-4:2006 §4.6.2(1)P–(3), page 35](https://www.phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=35) requires freeboard at least equal to the slosh wave height where the contents are toxic or piping damage or foundation scour could follow. The lower-consequence workflow can record verified roof uplift resistance or a controlled spillway. The check takes the project wave height and geometry as inputs. Calculation of wave height stays in the corresponding Annex A workflow, and the mitigation branch requires a project evidence reference.

C98-38 / ST-17 adds a fresh selectable case below silos, tanks and pipelines. It shows the source and explanation for qualitative findings. The bilingual editor scenario first exercises mandatory freeboard with a roof claim present, then changes consequence class and verifies the reference-backed qualitative result. The numerical branch also covers genuine zero wave height and rejects nonfinite inputs.

| Verification | Result | Receipt |
| --- | --- | --- |
| Neutral cases compared with independent SQLite decision model | 15 passed | `20261213T075437662Z-47632-9cdter` |
| Actual Rust evaluator in isolation | 15 vectors and two nonfinite probes passed. Syntax checked on four owning sources. | `20261213T075437664Z-47631-w0h6yj` |
| Authored schema and native input registration parity | Two tests passed | `20261213T075437661Z-47633-nyd5dq` |
| Stock trace | 15 families, including 92 EN 1998 rows | `20261213T075437659Z-47630-mixntl` |
| Six-file local suite | 112 passed, 2,763 assertions, 57 hosted cases skipped | `20261213T075516395Z-48547-djz35o` |

Integrated native editor execution and the mounted bilingual scenario still need a signed candidate containing this change. The active Play cut was captured before ST-17.
