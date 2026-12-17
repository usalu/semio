# EN 1998-4 pipeline behaviour factor and support resistance

13 December 2026 at 08:46 UTC.

C98-43 / ST-22 checks the selected pipeline behaviour factor for documented non-isolated welded steel above-ground pipe, with strict radius-to-thickness bands below 50 and below 100. A valid selected value q gives the corresponding support action multiplier, then one matched seismic force effect is compared to the design resistance. An excessive q prevents a support verdict. The support action multiplier uses the q actually applied in the analysis and does not determine the supporting structure's own behaviour factor. [EN 1998-4:2006 §§5.5(3)–(4) and 5.6(1)P, document page 39](https://phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=39)

The Part 4 catalogue now has separate English and German sections for silos, tank systems, above-ground pipelines and buried pipelines. All 22 existing and new Part 4 trace rows remain in the catalogue. The mounted scenario is authored for the r/t = 50 boundary, a numeric support result with q = 2 and its unverified state with q = 3. The native overview law also checks that the buried-pipe alignment case remains addable after the regrouping.

| Verification | Result | Receipt |
| --- | --- | --- |
| Neutral fixture and independent SQLite evaluation | 20 pipe and support cases passed | `20261213T084043983Z-95093-227go5` |
| Exact Rust numerical kernel | 20 cases and two nonfinite probes passed. Three owning source roots parsed. | `20261213T084424400Z-298-4afv96` |
| Authored schema and native input registration parity | Two tests passed | `20261213T084441099Z-795-0mk7qd` |
| Stock trace verification | All 15 families, EN 1998 at 97 rows | `20261213T084441114Z-794-2nychz` |

An isolated result does not establish mounted behaviour or whole-pipe or multi-support design completeness. Integrated editor checks and the hosted scenario remain unrun. The saved source delta preserves the regrouping and integration changes against the currently held Play cut. The cut already contained the numerical solver and neutral fixture, which were checked byte-for-byte against the working files.
