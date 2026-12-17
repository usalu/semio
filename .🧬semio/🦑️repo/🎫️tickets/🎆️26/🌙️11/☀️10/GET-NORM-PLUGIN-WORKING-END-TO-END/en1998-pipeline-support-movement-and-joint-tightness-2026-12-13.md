# EN 1998-4 Pipeline Support Movement and Joint Tightness

C98-45 / ST-24 gives the above-ground pipeline overview separate inputs for direct ground support and supports on different structures. A reference identifies the support pair, direction and engineering assessment. The ground route exempts the movement calculation when ground failure and permanent deformation are documented as unlikely. The structural route accepts a matched relative seismic response. It can also compute a conservative upper bound for one direction by summing both absolute support displacement peaks. It reports an informative movement magnitude for use in design. [EN 1998-4:2006 §5.3.3, document page 37](https://www.phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=37)

C98-46 / ST-25 evaluates the recorded tightness evidence for an identified above-ground pipe joint. It requires the signed axial displacement and simultaneous rotation of the governing combined deformation at the minimum operating seismic level. Both the governing analysis and the qualification source must be identified. A documented risk of damage that could impair tightness fails the evidence check. The case uses the documented joint assessment for the supplied combination and imposes no generic joint capacity. [EN 1998-4:2006 §5.6(2)P, document page 514](https://gaprojekt.com/wp-content/uploads/2021/11/Eurocode-8-Design-of-structures-for-earthquake-resistance.pdf#page=514)

The English and German overview now follows the work order of support motion, seismic analysis, support verification and joint tightness. Each new trace row opens its own editor case with an initially unconfirmed basis.

| Verification | Result | Receipt |
| --- | --- | --- |
| Support movement independent SQLite | 17 fixture cases passed | `20261213T090247350Z-21918-afo8zx` |
| Support movement exact isolated Rust evaluator | 17 cases and three finite-domain probes passed | `20261213T090535851Z-25647-5c3im1` |
| Joint tightness independent SQLite | 15 fixture cases passed | `20261213T090720600Z-27527-g4jv59` |
| Joint tightness exact isolated Rust evaluator | 15 cases and three finite-domain probes passed | `20261213T091019636Z-30310-ncieyf` |
| Authored schema and native input registration parity | Two passed | `20261213T090951395Z-29674-rcqfli` |
| Stock trace parity | All 15 families, EN 1998 at 100 rows | `20261213T090951390Z-29673-t245s4` |
| Six-file local suite | 113 passed, zero failed, 2,795 assertions and 57 hosted cases skipped | `20261213T091204195Z-32327-pt8etx` |

Both new integrated native case tests and bilingual interactive browser scenarios are staged in source. Neither integration is represented by the isolated harness or the skipped browser cases.
