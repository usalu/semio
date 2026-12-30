# Catalog fallback and page recovery

The previously staged package reproduced the race in Chromium. I aborted the known asset's first hashed module request, delayed the catalog manifest and served the shipped 404 document for the recovery URL. The asset reached ready, but the page navigated once and requested the asset three times. One failed request was followed by successful reads in the original and recovery documents.

The new startup script associates each observed Vite preload error with its actual error object. A direct-asset consumer can hold that decision while it tries the exact category/asset through the manifest. A recovered or cancelled consumer suppresses an otherwise unclassified reload for its own failure. A failed fallback and an independent required import still trigger guarded recovery. The latter can do so after the original timer has fired. Normal input validation and fetch failures without a matching Vite event do not request page recovery.

The site suite passed 16 tests, including delayed success, delayed failure, cancellation, an independent required consumer sharing the error, and an error with no Vite event. Seven existing independent Chromium stale-chunk comparisons passed. The focused archive test run passed 66 cases with the opt-in catalog test skipped. Its direct-fallback cases check the complete pending-to-settled sequence while the fallback asset read is held.

The repo test prerequisite remained blocked by the capacity ledger reader 10 versus live format 11 and missing sealed task kernel. The local native runner exercised the site and archive regressions.

The 465 authored revisions were checked against the previously byte-verified package before reuse. No authored catalog inputs were changed.

## Exact package behavior

- In Chromium and WebKit, an aborted asset-module request and delayed manifest produced two asset requests, one manifest request and zero replacement navigations when fallback succeeded. When fallback was also unavailable, both engines waited for the manifest, made one guarded Pages recovery navigation and reached the ready model. These cases preserved the query and hash.
- Automatic facing passed all eight real-athlete combinations at 390 and 1,440 CSS pixels in Chromium and WebKit. It recognized both volleyball backpedal clips, kept each explicit facing override, and preserved positive progress along the route. Signed mixed phases, dwell inheritance and decoded GLB/FBX are covered by the focused [automatic-facing verification](../STAFFAGE-AUTOMATIC-SIGNED-TRAVEL-FACING/verification.md).
- Uninterrupted direct-detail startup used exactly one asset and zero full manifests before ready in both languages and both engines. One manifest loaded for Up navigation. An independent Three.js reader reopened all 12 GLB scenes with the manifest blocked. Both engines also verified startup retry with the full package, including denied session storage, and the 44 CSS-pixel timeline context trigger and wait action.
- The packaged Chromium touch workflow downloaded SVG, PDF, DXF, DWG, GLB and FBX and decoded changing WebM and MP4 frames. It checked the PNG sequence. Chromium and WebKit verified English and German floor-plan style settings by touch at 320 CSS pixels and by keyboard at 1,440.
- React TypeScript checking passed.
- The public URL returned an older entry than the checkout. Its custom missing route returned HTTP 404 with the same archive document as that deployed site's index and 404 document. [Public Pages comparison](../REDUCE-STAFFAGE-COLD-STARTUP-WORK/public-pages-evidence.md)
- Installed Firefox checked the overview, browse, direct-detail and floor-plan routes at 320, 768 and 1,440 CSS pixels with zero page errors or document overflow.
- The full React suite completed in one native worker. All 78 files passed, with 691 passing tests and the opt-in catalog test skipped. That separate catalog case passed with the previous verified package's unchanged authoring proofs. The isolated next-milestone volume-part modules were absent from the bundled module list, and captured source checksums matched after excluding only those unbundled files.
- The package was byte-verified in the local Staffage Pages checkout. It contains 2,941 generated files totaling 213,845,493 bytes. The publisher removed 40 superseded files and the longest staged path remains 125 UTF-16 code units. Physical-device checks and the public deployment of this exact package remain open.
