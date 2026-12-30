# Selected rendition loading

The detail viewer and each comparison pane request the selected authored style once its view can use it. Realistic and analytic views skip alternate rendition requests. Loading preserves the realistic preview and exposes localized progress and cancellation. The reader cache lets another pane finish a shared request after one pane cancels, and retry clears a selected rendition failure before requesting it again.

The test suite reproduced eager loading and missing retry before implementation. The focused style, comparison and direct-detail tests passed all 37 cases, including external React Testing Library interactions, shared cancellation, network failure and retry. The prototype Chromium and WebKit probes both saw no alternate style on the cold realistic model, then exactly Goofy and Retro on explicit selection. Both exercised pending cancellation and successful retry, and toggling a loaded style reused its module.

The repo-native test runner did not execute because it could not promote the live kernel with capacity ledger format 11 and reader 10. Native tools verified the source under the existing fleet fallback.

## Release candidate

Source captured before and after Vite transformed the runtime matched. The release includes 5,270 files totaling 335,060,853 bytes, beginning at `🌐️-DGkCR7Ag.js`. JavaScript and JSON payloads were sealed, the entry closure stayed split, and all 21 external overview symbol groups resolved. The exact Chromium and WebKit model and comparison probes fetched only explicitly chosen styles. Both engines also confirmed requested 1:50 and unavailable 1:999 model routes without downloading other scale data.

The three-pair cold Chromium profile used a 390 CSS pixel phone viewport, 4× CPU slowdown, 150 ms latency and a 200,000 B/s download. Median model readiness improved from 7,875 to 7,469 ms. Compressed JavaScript before readiness decreased from 742,459 to 609,213 bytes, with the selected 41,969-byte scale part constant. Median control readiness was 4,981 and 4,964 ms respectively. Total bytes varied with background resources. These comparisons describe this fixture and profile.

All 712 enabled React tests and all 16 site tests passed. The packaged touch composition workflow downloaded SVG, PDF, DXF, DWG, GLB, FBX, WebM, MP4 and a PNG sequence. Chromium and WebKit passed the 50-case responsive route matrix. The captured shared viewer controller also contained the optional initial-configuration callback developed separately, which existing Staffage code did not call in this release.

The exact package was copied to the Pages checkout and verified byte-for-byte, with 42 superseded output files removed.
