# Interactive route editing release

Release scope includes phase boundary validation, accessible Plan waypoint removal, the interactive 3D editor, and an earlier selected-scale fetch. Exact-package testing will cover pointer, keyboard, touch-sized viewport, angle changes, context actions, view switching, and saved route state. Browser suites and independent format readers will cover background export behavior. Keep the existing verified Pages package available during candidate verification, then byte-compare the staged replacement.

Deployment to the public site is reserved for the checkout owner. Physical mobile and tablet behavior requires separate evidence.

## Candidate construction

The prior verified Pages checkout supplied 465 unchanged catalog revision proofs. The repo test runner was retried and failed before execution because it could not promote the live kernel with capacity ledger format 11 and a reader for format 10. Native build, test and browser tools were used under the release fallback.

## Exact candidate

The release contains 5,270 files totaling 335,060,173 bytes and starts from `🌐️-Bnh_MfNQ.js`. Source checksums matched before and after the build. No deferred placeholders remained in JavaScript or JSON. All 21 overview symbol groups resolved. React TypeScript checks passed, along with 709 enabled React tests and all 16 site tests. The default long catalog test remained gated.

Chromium and WebKit passed the exact Plan waypoint focus and pointer capture checks, and localized phase-boundary correction and persistence. Simulated entry download failures recovered the original route through the packaged Pages 404 document and static retry, including blocked session storage. The touch composition workflow selected a floor-plan representation and downloaded SVG, PDF, DXF, DWG, GLB, FBX and PNG sequence. Chromium decoded changing frames in the WebM and MP4 exports.

In the paired throttled startup comparison, the selected 1:100 volume fetch was initiated 194 ms earlier, median 5,289 to 5,095 ms. Browser-reported network request start moved from 5,333 to 5,352 ms, so the fetch initiation advance did not produce an earlier recorded wire request. Median first frame moved from 7,821 to 7,666 ms across three cold runs on each package. Each sample requested only 1:100.

Chromium and WebKit passed the exact 3D keyboard and context workflow at 390, 768 and 1,440 CSS pixels. Trusted desktop mouse input committed waypoint movement in both engines, discarded an abandoned capture, and orbited the camera with no change to the authored point. The controls reprojected while the camera moved.

The Pages checkout was verified byte-for-byte, with 44 superseded output files removed. Its longest generated path is 125 UTF-16 code units.

[Plan focus and hover](../STAFFAGE-ACCESSIBLE-CONTEXTUAL-INTERACTIONS/waypoint-focus-verification.md), [phase validation](../EXPLAIN-INVALID-STAFFAGE-MOVEMENT-PHASE-BOUNDARIES/verification.md), [selected-volume startup](../START-SELECTED-STAFFAGE-VOLUME-EARLIER/findings.md), [quick export and prior device matrix](../OFFER-EVERY-AVAILABLE-STAFFAGE-ASSET-FORMAT-IN-QUICK-EXPORT/verification.md), and [Firefox MP4 fallback](../EXPORT-STAFFAGE-ASSET-MP4-WHEN-THE-BROWSER-RECORDER-LACKS-AVC/verification.md).

The checked-out Pages files also passed the alternate quick-export menu on mobile-size and desktop-size Chromium and WebKit. Pdfjs decoded the quick PDF as one page, Three.js loaded the animated FBX, and ezdwg read 69 entities in the DWG. A failed scoped model head fell back to the full asset in both engines with one request per asset path and no replacement page navigation.

The checked-out responsive matrix passed all 50 route and viewport combinations in Chromium and WebKit across phone portrait, phone landscape, tablet portrait, tablet landscape and desktop. No measured route overflowed. At 390 and 768 CSS pixels, the staged Chromium CDP touch gate previewed a waypoint, canceled the edit on a mixed waypoint/canvas gesture, and preserved ordinary pinch zoom with updated handle projection. WebKit exercised the mixed-pointer path through synthetic events. Physical mobile and tablet verification remains open.
