# IFC editor R219 release evidence

R219 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,529,381 bytes. Inventory SHA-256 is `e32fba26a0c894e31941a586ce9f3940b99f93cb2180009f5ca33480f1ad5624`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

IFC4.3 preview accepts an explicitly authored 3D Cartesian fallback for a represented product with an eligible linear placement and valid resolved parent. Preview refuses malformed, unstable, missing or cyclic frames. The original placement traversal still governs geometry editing. A localized warning identifies the product, its linear placement and the authored Cartesian axis. Alignment evaluation remains outside this preview path.

The original official `linear-placement-of-signal.ifc` now renders 25 products and 33 meshes totaling 3,512 triangles. Chromium focused signal #3020, produced 343 selected pixels, exposed the warning with #3020, #3021 and #6303 in English and German, and downloaded the original source bytes. An independent analytic calculation verifies the straight and level placement of #3020. IfcOpenShell decoded the exact authored Cartesian and parent axis records. Whole-file coverage remains partial with 28 unsupported-item and 33 unsupported-style diagnostics. The 46-file ordinary extractor corpus now renders 127 products in 36 files with 27,700 triangles. [Independent placement audit](ifc-linear-signal-placement-audit.md) · [Candidate evidence](ifc-linear-fallback-plan.md)

The property transition preflight also fences against source replacement before committing. Normal transitions, history, localization and guards are covered; a replacement during the source scan was not induced.

| Verification | Run |
| --- | --- |
| Composed strict TypeScript and two-build authentication | `20261229T174955460Z-17971-x7vwih`, `20261229T175009138Z-23073-gsceo3` |
| Exact Chromium, seven tests and 100 assertions | `20261229T175019108Z-25766-lex2jp` |
| Guarded source installation | `20261229T175038132Z-30873-5qavzj` |
| Ordinary build and strict source TypeScript | `20261229T175046197Z-34451-rydlk0`, `20261229T175046197Z-34450-iu8cfy` |
| Corpus and catalog summary | `20261229T175052326Z-36076-5yukxu`, `20261229T175106437Z-39847-vpt551` |
| Ordinary build byte match | `20261229T175052313Z-36075-76k3ud` |
| Stage and independent installed byte comparison | `20261229T175057429Z-37379-dce2ip`, `20261229T175106439Z-39846-had88h` |

The 101-file Chromium sweep ran in eight sequential light slices. Seven slices passed and the desktop inspector alignment case failed by 12.39 px against its 30 px bound in `20261229T175038138Z-30872-fu89d3`. The width slider occupied the first inspector row; the next candidate relocates it below the primary edit controls. Managed native compilation and authenticated shared editing are open. [Production gates](ifc-production-gates.md)
