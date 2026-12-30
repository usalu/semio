# IFC editor R240 release evidence

R240 is staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,575,072 bytes with inventory `ae91aec0923b4f3a63f1e47104067d1594e42a3edb202fd55dc1d1936181a506`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

An unshared IFC2x3 occurrence property with an admitted positive-length value and proven SI length unit can be edited directly in the retained IFC. The original Wellness Center model's Roughness on occurrence #246 through #344, #318 and #317 was changed from 914.4 to 914.4000000000000001 mm. The exact STEP token `9144000000000000001.E-16` survives worker transport, Undo, Redo and draft replay. The edit replaces one numeric source slot and preserves the other 3,463 records and the property unit. Equivalent formatting leaves the history cursor and redo intact. Eligibility refuses type-origin and shared properties, unresolved units and unsupported numeric magnitude; applying a nonpositive value fails without mutation.

The retained scanner requires a finite, nonzero binary64 approximation for the admitted positive magnitude. The saved value retains its exact decimal coefficient and exponent. WebIFC's numeric view reports the rounded 914.4, and its independent source/property check verifies the exact exported token and unit.

| Verification | Runs |
| --- | --- |
| Exact composed Chromium, native edit, draft restore, equivalent no-op, refusal, earlier unit/quantity and IFC4 regressions, 8 tests and 128 assertions | `20261229T201612266Z-34617-xnoabf` |
| Independent WebIFC of Chromium and Firefox actual downloads | `20261229T201656138Z-40351-om0htr`, `20261229T201748193Z-47155-p1cfiz` |
| Stock Firefox 162.0.1 exact native edit, Undo and Redo; selected directrix also verified | `20261229T201726219Z-44284-az8tm7` |
| Real edition owner, 9 tests and 40 assertions, including a synthetic explicit SI assignment | `20261229T201548148Z-31559-dfneid` |
| Composed strict TypeScript and independent package authentication | `20261229T201551333Z-31817-e219b7`, `20261229T201612041Z-34524-5rqec6` |
| Guarded install, ordinary build, strict TypeScript and ordinary byte match | `20261229T201646801Z-39183-6kf7m3`, `20261229T201649384Z-39578-1odqfc`, `20261229T201649373Z-39579-velsgq`, `20261229T201656148Z-40352-6dtodj` |
| Stage and independent installed byte match | `20261229T201701715Z-41071-e9ex5d`, `20261229T201701872Z-41086-fmy5u8` |

Full exact Chromium passed 165 tests and 1,674 assertions across 128 files in `20261229T201916432Z-58522-0a5n6r`. Independent receipt validation passed in `20261229T202418713Z-87662-i1yrkc` against case inventory `5d64bb8d65b57b6c1fe8dea27348d418194b19a0157308683127deb3e8eb23f7`. Exact Axe passed both locales at 390 and 1280 px in `20261229T202238271Z-82456-8q238e`. System WebKit R240 was queued twice and stopped at its bounded admission timeout, before browsing, in `20261229T202115930Z-74649-yny71l` and `20261229T202427067Z-88147-r3ofik`. Its R234 native IFC4 edit and PNG evidence remain valid. The source, unit proof, ownership fences and remaining performance limits are in the [native exact-edit report](ifc2x3-positive-native-report.md). [Production gates](ifc-production-gates.md).
