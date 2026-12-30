# IFC editor R221 release evidence

R221 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,531,034 bytes. Inventory SHA-256 is `5ccacf0871e6e04e4dd884782dfe7bc24f9cb192898585c50abf9391c1f50d41`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

IFC4.3 users can change the height of a supported upright solid round column when the occurrence owns the extrusion and circle profile. Existing units, placement, radius and other STEP records stay intact. The editor rechecks native ownership, selection, source and history revision before publishing an inspected preview. The exact browser edited the rotated-storey column from 3 to 4 m, preserved the draft through English to German, changed the real preview, exported a single changed STEP row, restored the original bytes with Undo and reopened the final state. Zero-height input and unsupported ownership were refused.

IfcOpenShell 0.8.4 independently decoded the actual candidate browser download (SHA-256 `dd79c62dcac5745aab8a7a306670ff26efd84825ecdd46b063a4aff27cac6b56`). It retained the 0.2 m radius and rotated parent, measured a 4 m depth and reported tessellated volume 0.5010231635 m³ against analytic 0.5026548246 m³. Circle radius authoring remains open. [Ownership, neutral and browser evidence](ifc-round-column-plan.md)

| Verification | Run |
| --- | --- |
| Composed strict TypeScript and two-build authentication | `20261229T175809021Z-56388-f8gz35`, `20261229T175816071Z-58259-0nb79v` |
| Neutral source and preview, five tests and 25 assertions | `20261229T175506038Z-5861-f9elvb` |
| Independent candidate browser IFC oracle | `20261229T175434676Z-96862-hzkxw9` |
| Missing dependency generation and isolated pinned installation | `20261229T175844432Z-66029-pxi45l`, `20261229T175947499Z-84521-qko53h` |
| Exact Chromium, seven tests and 97 assertions | `20261229T180054570Z-5867-7dud8z` |
| Source install, ordinary build and ordinary TypeScript | `20261229T180115224Z-11578-prlzah`, `20261229T180120170Z-13034-8323qc`, `20261229T180120169Z-13033-d13j1d` |
| Ordinary build byte match | `20261229T180126443Z-14807-cf71rt` |
| Stage and independent installed byte comparison | `20261229T180130220Z-15869-ser2xs`, `20261229T180133943Z-16743-hm2lpo` |

R220 passed 124 tests and 1,217 assertions over 101 files. Its exact system WebKit retry exhausted its queue/execution bound before host launch (`20261229T175704861Z-38893-0o8q4l`); the previous R204 system-browser PNG verdict remains. Managed native compilation and authenticated shared editing are open. [R220 release evidence](ifc-r220-release.md) · [Production gates](ifc-production-gates.md)
