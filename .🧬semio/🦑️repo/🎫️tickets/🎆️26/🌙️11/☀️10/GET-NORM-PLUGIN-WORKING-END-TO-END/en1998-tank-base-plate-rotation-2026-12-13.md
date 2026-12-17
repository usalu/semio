# EN 1998-4 tank base plate rotation

13 December 2026 at 08:11 UTC.

C98-40 / ST-19 adds the plastic hinge rotation of an unanchored cylindrical steel tank's base plate to the English and German overview, before A.10 shell stability. It evaluates A.61 from documented edge uplift, base separation and radius. The 0.20 rad Annex estimate is selectable only on the documented 0.05 maximum steel strain and 2s plastic hinge basis, and a project-specific capacity requires its own reference. The demand must be strictly less than capacity. Roundoff within four binary64 relative epsilons of equality is treated as equality to avoid a spurious pass. A documented no-uplift case has an applicability result with evidence. A contradictory uplift record, a missing basis or geometry outside partial base separation yields unverified.

[EN 1998-4:2006 Annex A.9.5, pages 76–77](https://www.phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=76)

| Verification | Result | Receipt |
| --- | --- | --- |
| Neutral fixture and independent SQLite evaluation | 20 cases passed | `20261213T081109292Z-66614-4lfesa` |
| Exact Rust numerical kernel | 20 cases and two nonfinite probes passed. Three owning native roots parsed. | `20261213T081109286Z-66615-iq1gvl` |
| Authored schema and native input registration parity | Two tests passed | `20261213T081109291Z-66617-u4h0na` |
| Stock trace verification | All 15 families, EN 1998 at 94 rows | `20261213T081109305Z-66616-si26gx` |
| Six-file local suite | 112 passed, 2,769 assertions, 57 hosted cases skipped | `20261213T081109292Z-66618-7p56o7` |

The integrated native editor law and mounted bilingual route still need execution. The check uses project-supplied uplift geometry from the analysis and does not compute global tank uplift or certify corner integrity. Whole-shell course assessment is a distinct workflow under development.

The A.10 steel shell evaluator also passed all 15 cases and its two basis probes after the shared numerical kernel moved to the tank formula owner (`20261213T081135796Z-67533-tb5yvp`). The 08:12 ticket delta captures both workflows against the held source cut for selective recovery.
