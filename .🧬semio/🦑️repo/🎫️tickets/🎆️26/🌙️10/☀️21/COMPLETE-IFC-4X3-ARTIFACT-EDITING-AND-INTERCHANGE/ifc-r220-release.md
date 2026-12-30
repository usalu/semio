# IFC editor R220 release evidence

R220 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,529,381 bytes. Inventory SHA-256 is `ea608fd7c5512362b1126e7313ec19c54a875b85f72a9d6fe4fffceab1bf17b7`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The R219 whole sweep exposed a desktop layout regression. The width slider occupied the first inspector row and pushed the primary edit panel 42.39 px below the viewport start against a 30 px bound. R220 places the slider after the primary edit controls. The desktop 1440 px workspace and mobile 390 and 320 px layouts passed the unchanged regression. Keyboard resizing, persisted width and official signal focus/export passed on the same package.

| Verification | Run |
| --- | --- |
| R219 whole-suite regression | `20261229T175038138Z-30872-fu89d3` |
| Strict virtual TypeScript and two-build authentication | `20261229T175354443Z-85760-e88r2w`, `20261229T175400460Z-87444-r8xpi7` |
| Exact Chromium, three tests and 46 assertions | `20261229T175408897Z-89621-z8trwt` |
| Guarded install, ordinary build and ordinary source TypeScript | `20261229T175418330Z-92370-j1wcm4`, `20261229T175424200Z-93926-efeds7`, `20261229T175424200Z-93925-4pox4k` |
| Ordinary build byte match | `20261229T175434669Z-96866-cbjest` |
| Stage and independent installed byte comparison | `20261229T175439087Z-98100-qhyoy2`, `20261229T175443129Z-99248-vudq1h` |

The exact Chromium sweep passed 124 tests and 1,217 assertions across 101 files in eight sequential light slices (`20261229T175418309Z-92371-yi8ycn`). Independent verification matched the release pin and case fingerprint (`20261229T175640615Z-32340-5gb4bv`). Stock Firefox 162.0.1 isolated profile focused signal #3020, produced 345 selected pixels, verified both locales and downloaded the original IFC byte for byte. It also edited and downloaded the opening regression (`20261229T175618567Z-26286-rh781m`). Only index.html changed from R219 (`20261229T175609186Z-23874-ki9ewu`). [R219 signal preview](ifc-r219-release.md) · [Production gates](ifc-production-gates.md)
