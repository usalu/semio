# IFC editor R232 release evidence

R232 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,546,784 bytes and have inventory `a0eabb0e237b778f7db44b6dd98b05f64dbfc6d1beec056a29225c45867439aa`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The native IFC2x3 quantity inspector now resolves the official slab's independently declared project units. Depth is in mm, area in m² and volume in m³. A valid explicit SI unit wins. Missing, ambiguous, unsupported and incompatible assignments retain the unresolved presentation. The bounded cooperative unit scan preserves the parsed numeric values, query cancellation and stale-revision fence. Chromium verified the official and synthetic unit cases in English and German with byte-exact native downloads. [Unit scope and independent WebIFC](ifc-earlier-unit-release-candidate.md)

The native shape validator reuses parsed reference syntax during one walk. It resolves against the current schema document on each use and retains existing validation, branch selection, progress and cancellation. The isolated candidate improved median time to the official landscape fixture's first stable rendered frame from 1,638 to 1,600 ms in five interleaved pairs. All ten frames shared the exact canvas raster SHA-256 `13e10093e5cc0256d3ea0bd24dffa5e6086dcfbc4d096bc27e5f693875cdc45b`. This measurement covers one fixture and environment. Ajv agreed on all four schema roots, and current native validation preserved exact result and progress traces. [Performance evidence](ifc-shape-reference-performance.md)

| Verification | Runs |
| --- | --- |
| Composed strict TypeScript and independent package authentication | `20261229T191409251Z-49456-lkuqig`, `20261229T191425975Z-50021-jl9v0h` |
| Focused exact Chromium, 6 tests and 83 assertions | `20261229T191435676Z-50198-czw3jw` |
| Ordinary source owner and schema tests, 23 tests and 76 assertions | `20261229T191502552Z-50915-nry4xd` |
| Source install, ordinary build and ordinary TypeScript | `20261229T191455114Z-50670-ikuann`, `20261229T191502552Z-50916-biz48e`, `20261229T191502555Z-50917-r3ceua` |
| Stock Firefox 162.0.1, official IFC2x3 SI units and IFC4 read-only real with exact downloads | `20261229T191541665Z-51974-k4r432` |
| Ordinary asset match, stage and independent installed match | `20261229T191508477Z-51079-ijs0s2`, `20261229T191517117Z-51313-85kyee`, `20261229T191520875Z-51401-p7jwlr` |

Complete exact Chromium passed 150 tests and 1,491 assertions across 119 files in `20261229T191455114Z-50669-rp0qwv`. Independent receipt verification `20261229T191852389Z-65481-sn1bnw` confirmed case inventory `a768ab7a345a8fad3ed5f28749a26760570a0f06ee371a09421f52d2c0daf888`. Managed ACK and authenticated shared editing are open. [Production gates](ifc-production-gates.md)
