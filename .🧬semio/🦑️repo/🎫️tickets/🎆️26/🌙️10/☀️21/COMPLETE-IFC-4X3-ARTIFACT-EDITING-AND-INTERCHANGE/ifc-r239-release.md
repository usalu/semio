# IFC editor R239 release evidence

R239 staged and independently byte-verified eight files totaling 6,564,349 bytes with inventory `63829388d005d4cf5a0b237f15edd9385577a21a2a922b90d000c7d9a280915d`. R240 superseded it. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Viewport projection, painting and final canvas publication can fail without stranding a job or losing the open IFC. R239 clears progress and stale hit-testing, disables PNG until a successful draw, and reports a localized recovery message. Fit or another valid viewport action redraws explicitly. Native IFC export remains available.

| Verification | Runs |
| --- | --- |
| Exact R237 progressive repaint fault and missing recovery | `20261229T200341951Z-76302-oayxgc`, `20261229T200916211Z-85445-prbn77` |
| Exact R239 Chromium, progressive and synchronous failures, sections, keyboard directrix and viewport Stop, 7 tests and 71 assertions | `20261229T201228584Z-5524-dwjcbf` |
| Exact R239 Chromium, dedicated progressive, synchronous and final-publication failure cases, 3 tests and 22 assertions | `20261229T201344075Z-15368-s0y6oj` |
| Composed strict TypeScript and independent package authentication | `20261229T201158600Z-1594-rkwxpt`, `20261229T201209020Z-2886-72llvr` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T201248533Z-8182-4oa578`, `20261229T201248729Z-8188-eus4lm`, `20261229T201248689Z-8187-drc60t`, `20261229T201254696Z-9105-kdsz8w` |
| Stage and independent installed byte match | `20261229T201303654Z-10361-ym5ruq`, `20261229T201303790Z-10367-sasy2p` |

The exact R239 sweep `20261229T201406242Z-18127-0qej7s` recorded a 60-second timeout in the previously passing angle test. The same pinned package passed the angle test in 0.855 seconds in isolated `20261229T201805635Z-49315-n60wsj`. The cause of the one full-sweep timeout remains unknown. The recovery tests passed in both focused Chromium and the complete sweep. The exact R238 complete sweep passed 160 tests and 1,634 assertions across 127 files. [Renderer evidence](ifc-frame-error-release.md) · [R238 evidence](ifc-r238-release.md) · [Production gates](ifc-production-gates.md).
