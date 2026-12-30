# IFC editor R253 release evidence

R253 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,609,385 bytes with inventory `a4fa77dd49cc7ecc0e7d696f03fdec50035109486d4b7c0b69d2c1b1c6b8ad5f`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Section controls now use the visible geometry range when isolating a selected object. Each axis starts within that object. Ending isolation restores the previous full-model section configuration. On the original IFC4.3 grid-placement fixture, two axes previously clipped all 19,497 measured object pixels. After the fix, X, Y and Z retained 14,286, 14,930 and 10,216 pixels. The native IFC download matched the original bytes.

| Verification | Run |
| --- | --- |
| Frozen source, scope and independent WebIFC/Three placement | [Section candidate](ifc-isolation-section-release.md) |
| Exact Chromium section and local-copy regression, 3 tests and 12 assertions | `20261229T214625910Z-22583-ctu38w` |
| Exact Chromium reference axis visibility across isolation and sections | `20261229T214706910Z-25106-55a5te` |
| Two independent builds authenticated against the frozen candidate | `20261229T214608158Z-21439-uh62op` |
| Guarded install, ordinary build, strict TypeScript and independent package match | `20261229T214651497Z-24277-cg13ic`, `20261229T214659587Z-24635-zixjfg`, `20261229T214659669Z-24634-z36imw`, `20261229T214736416Z-27127-5pl8ku` |
| Pages stage and independent checkout match | `20261229T214742205Z-27503-cryflw`, `20261229T214742434Z-27520-bx23mk` |

[R252 evidence](ifc-r252-release.md) · [Production gates](ifc-production-gates.md)
