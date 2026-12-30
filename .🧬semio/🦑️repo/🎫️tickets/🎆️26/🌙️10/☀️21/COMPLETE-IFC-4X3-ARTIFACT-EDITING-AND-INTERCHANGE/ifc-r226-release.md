# IFC editor R226 release evidence

R226 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,537,987 bytes. Inventory SHA-256 is `5d0c02c80a38309ea0e806bf10af6304888b6692f30d3d2329a9d0beca9f498d`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

IFC4.3 preview now accepts a model containing one explicit planar open shell or manifold closed shell through the shared face-shell validation. Non-shell records, multiple shells and invalid closed shells produce specific refusal diagnostics. The original official Infra-Road file now displays all 20 open road surfaces. Independent WebIFC matched four world vertices and two triangles for each occurrence, with maximum difference 7.11e-15 m after coordinate conversion. A synthetic closed box independently measured 6 m³. Chromium isolated #179, saw two authored white surface fills, retained the unrelated #553 diagnostic and downloaded the original file byte for byte. [Scope and independent geometry](ifc-shell-surface-preview-report.md)

| Verification | Run |
| --- | --- |
| Source and neutral schema, eight tests and 32 assertions | `20261229T183243155Z-6248-jftr6d` |
| Existing face surface regression, 57 tests and 333 assertions | `20261229T182832063Z-63121-jrxnvk` |
| Independent WebIFC open surfaces and closed box | `20261229T183136594Z-99259-mplho2`, `20261229T182814193Z-59546-rn2usa` |
| Exact compiled Chromium, one test and four assertions | `20261229T183200546Z-2056-bewsda` |
| Composed strict TypeScript and two-build authentication | `20261229T183357524Z-12623-klv9u9`, `20261229T183406113Z-13364-wvp1mu` |
| Source install, ordinary build and ordinary TypeScript | `20261229T183422253Z-14803-ojeax3`, `20261229T183427891Z-15361-k52o1s`, `20261229T183427892Z-15360-xgf7k8` |
| Ordinary build byte match | `20261229T183434056Z-15942-kgd12v` |
| Stage and independent installed byte comparison | `20261229T183438442Z-16308-uzwtml`, `20261229T183442369Z-16611-io2wbn` |

Exact R226 passed 138 Chromium tests and 1,358 assertions across 110 files in eight sequential slices (`20261229T183527650Z-20220-306ecl`). Independent receipt verification matched case code SHA `e800d307e836d63672dfa04a15287ed7f39e2b897a37b71720d0ed1d5b56a23d` (`20261229T183837834Z-35913-t0q00w`). R225 passed 137 Chromium cases and 1,354 assertions over 109 files. The managed native ACK test reached the dependency compiler with its normal 1,306 MB reservation; final native and authenticated shared-editing verdicts remain open. [R225 radius and draft evidence](ifc-r225-release.md) · [Production gates](ifc-production-gates.md)
