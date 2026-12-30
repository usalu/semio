# IFC editor R222 release evidence

R222 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,533,948 bytes. Inventory SHA-256 is `68b3fbacd0c269c1410ff3c2b79b766794d41dd462f826a946a6bd9e486feb9a`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The opt-in IFC4.3 reference-axis overlay now draws supported 3D circular partial arcs. It verifies agreement between both authored trim forms, uses the declared master representation and applies the authored placement, units and tolerated sampling. Both original official beam files now show the authored arcs while retaining body diagnostics. The independent WebIFC and analytic check compared every emitted point, including a deliberate within-precision Cartesian-master case. The largest observed point difference was 1.8e-15 m. The numerical large-coordinate refusal is a conservative heuristic. The reference overlay is still disabled in section mode, and unsupported axes still show the localized explanation. [Scope and independent geometry evidence](ifc-circular-reference-axis-candidate.md)

| Verification | Run |
| --- | --- |
| Composed strict TypeScript and two-build authentication | `20261229T180407047Z-58919-2r49b0`, `20261229T180421589Z-62690-gqce21` |
| Neutral source, eight tests and 75 assertions | `20261229T180252664Z-38216-2m7fax` |
| Independent WebIFC and analytic geometry | `20261229T180252665Z-38215-ehtdsb` |
| Exact Chromium, eight tests and 101 assertions | `20261229T180441412Z-68139-6ukfhn` |
| Source install, ordinary build and ordinary TypeScript | `20261229T180459366Z-73081-rvw3a7`, `20261229T180507541Z-75375-p433gb`, `20261229T180507542Z-75373-b20vlq` |
| Ordinary build byte match | `20261229T180514368Z-77327-cru2bo` |
| Stage and independent installed byte comparison | `20261229T180518867Z-78579-54w2ux`, `20261229T180522684Z-79507-o5tufm` |

The exact R222 full Chromium sweep passed 126 tests and 1,241 assertions across 103 files (`20261229T180514324Z-77328-6ydv2n`). Its independent receipt checker verified all eight slices against inventory and case code (`20261229T180750165Z-20463-dekfkt`). Desktop and mobile English/German sizing passed axe and keyboard verification (`20261229T180643360Z-2185-icnf9f`). [Exact large-file profiling](ifc-r222-viewport-profile.md)

The prior R221 broad attempt missed isolated test imports and R222 used the recovered pinned test-only dependencies. Managed native compilation and authenticated shared editing are open. [Production gates](ifc-production-gates.md)
