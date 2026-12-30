# IFC editor R231 release evidence

R231 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,543,135 bytes and have inventory `954d1fe9bb43c79f0db0cb4d3125919cc9888bb772ec720eb7683ccb2149dee9`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The native IFC4 inspector now displays finite unitless IFCREAL single values as read-only binary64 approximations. The original Nakagin occurrence #16976 exposes rotation #25317 as 90 in English and German. Explicit-unit, complex, malformed and nonfinite values remain unsupported. The browser downloaded the exact bytes of the inspected file. [Source and independent WebIFC evidence](ifc4-actual-real-inspection-audit.md)

| Verification | Runs |
| --- | --- |
| Exact focused Chromium, 5 tests and 38 assertions | `20261229T190422258Z-31722-ro3wdp` |
| Ordinary source owner and schema, 7 tests and 22 assertions | `20261229T190457934Z-32880-kzbrh3` |
| Composed strict TypeScript and independent package authentication | `20261229T190358709Z-30906-5v34rz`, `20261229T190406331Z-31163-f3gxd5` |
| Guarded source install, ordinary build and ordinary TypeScript | `20261229T190451939Z-32658-nmei4r`, `20261229T190457955Z-32878-ccw8hs`, `20261229T190457928Z-32879-28q6ni` |
| Ordinary package match, stage and installed byte match | `20261229T190509103Z-33211-nt2l1b`, `20261229T190512861Z-33337-6uq61b`, `20261229T190517284Z-33453-mjfo1q` |
| Stock Firefox 162.0.1, official IFC4 and IFC2x3 inspections and exact native downloads from installed Pages checkout | `20261229T190605793Z-35106-1hpat2` |

Complete exact Chromium passed 149 tests and 1,455 assertions across 118 files in `20261229T190626097Z-36328-lkknuk`. Independent receipt verification `20261229T191013920Z-42707-ny0k9y` confirmed case inventory `f35b82e51899d4da823f5f209c59088b655d9cb5ae2598c02f1990ee8ff02825`. The managed ACK and authenticated shared Hub release gates remain open. [Production gates](ifc-production-gates.md)
