# IFC editor R257 release evidence

R257 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,619,120 bytes with inventory `497ef892a80bb29927cf004590d064b1259fa80ab9934629c8f8f9f0e71314f7`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4.3 files with a supported reference grid can display and fit that grid even when there are no body meshes. The view can be saved as PNG and the native file exports byte for byte. The test removes the body representation references from 25 columns and ten beams in a derivative of the original grid-placement fixture. WebIFC 0.0.81 independently verified all ten original grid curves and 35 products without representations in the browser download. The existing mixed model continues to use its body framing. [Grid axes evidence](ifc-r254-release.md)

Fit now follows the visible mesh bounds after objects are hidden. The editor unions precomputed boxes and preserves the current camera until the user presses Fit. In the two-wall test, the remaining wall grew from 21 to 290 pixels after Fit. The section controls followed the remaining wall's bounds and the native export retained its bytes. [Visible Fit evidence](ifc-visible-fit-release.md)

IFC2x3 local Identifier copies now support exclusively occurrence-owned sets containing up to 4096 properties, subject to the 64 active-copy cap. The exact native writer changes the chosen member token and appends the new property, preserving the ordered siblings and unrelated aliases. The real four-member set #332 was edited through the localized browser. A separately labeled synthetic case exercised two copied members in one set with exact branch replay and comment preservation. WebIFC confirmed 3,463 unrelated records in the real browser result. [Local copy evidence](ifc2x3-multimember-r255.md)

| Verification | Run |
| --- | --- |
| Exact Chromium grid-only, mixed grid, axis reuse and visible Fit, 4 tests and 31 assertions | `20261229T221348609Z-89604-baqe62` |
| Exact Chromium multi-member, branch replay and bilingual accessibility, 7 tests and 33 assertions | `20261229T221348609Z-89605-rsfmow` |
| Direct grid and circular geometry regressions, 11 tests and 101 assertions | `20261229T221420033Z-95245-5cwh9x` |
| Independent WebIFC on exact R257 grid-only and multi-member browser downloads | `20261229T221405069Z-92211-4wmnss`, `20261229T221420067Z-95255-s3kf6g` |
| Strict virtual TypeScript and independent package authentication | `20261229T221324340Z-85149-yj2r5b`, `20261229T221340069Z-87929-q7oart` |
| Guarded install, ordinary build, strict TypeScript and independent package match | `20261229T221419863Z-95200-16pjjk`, `20261229T221420057Z-95246-o8ioc5`, `20261229T221420023Z-95244-k6fl65`, `20261229T221434975Z-97847-3vyezi` |
| Pages stage and independent checkout match | `20261229T221440105Z-99143-fj7070`, `20261229T221440261Z-99159-76yono` |

[R256 evidence](ifc-r256-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 228 tests and 2,362 assertions across 180 files in `20261229T221524187Z-9289-zho4fp`. Independent receipt verification completed in `20261229T222231338Z-12603-rttz56` against suite inventory `c195679ca0445ebce3d5cd79788e69df4ef4d209f19bee37ac0918373d9e37dd`.
