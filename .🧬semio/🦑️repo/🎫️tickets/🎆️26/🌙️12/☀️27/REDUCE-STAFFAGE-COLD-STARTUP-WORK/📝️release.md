# Staffage startup and release verification

The catalog manifest now ships in the same compact, deflated document format as preview renditions. It is decoded once after language resolution. Individual catalog lookups use an indexed module table. Playground, Compare and Collections load on navigation or navigation intent. Data Saver suppresses speculative warming. The playground loads its visible palette previews and the assets already placed in the scene. The palette retains progress, cancellation and retry controls.

Cold Chromium measurement used three fresh 390 × 844 browser contexts per route, local HTTP, 4× CPU throttling and the first visible interactive element. JavaScript sizes are decoded resource sizes. They exclude the document and measure the script responses completed at the readiness check. The final phone-link accessibility fix added 163 decoded bytes to the entry after this measurement.

| Route | JavaScript before | JavaScript after | Median before | Median after |
| --- | ---: | ---: | ---: | ---: |
| Overview | 2,445,117 B | 1,958,249 B | 647 ms | 657 ms |
| Walking Commuter | 3,311,345 B | 2,704,407 B | 2,789 ms | 2,704 ms |
| Floor plan | 7,215,948 B | 3,842,148 B | 1,682 ms | 1,357 ms |

The compressed entry changed from approximately 720 KB to 712 KB under local gzip. The overview's timing difference was within the observed variation. The floor plan requested 14 scripts by readiness, down from 23. These measurements cover the tested desktop browser under emulation. They do not measure transport latency, low-memory mobile hardware or battery use.

The same static candidate produced SVG, vector PDF, DXF, AC1024 DWG, animated and still GLB, animated and still FBX, MP4, WebM and PNG sequence ZIP in touch-enabled Chromium and WebKit at 390 × 844. Both engines followed a curved route with a second clip phase, loaded the Goofy plan style and exercised placement and waypoint menus. The probe decoded changing frames in MP4 and WebM, read both FBX files with Three.js, and checked a trimmed GLB's time range. The phase assertion waits for the asynchronously committed storage projection. Both engines persisted independent concurrent favorite edits in IndexedDB and restored them after reload. The dedicated journal tests additionally exercised rollback, delayed writes and retention of 128 events during compaction.

Chromium and WebKit requested palette previews after scrolling, and each loaded the playground chunk on hover with ordinary networking and on click under Data Saver. One Chromium attempt timed out while opening the pane with several heavy browser jobs running. A separate rerun passed both networking settings. Installed Firefox 162.0.2 rendered the overview, all-assets page, Agave detail and floor plan from 320 to 1440 px without overflow or console errors. The full React test run surfaced a phone-list accessibility defect. Phone links now use the asset title as their accessible name and expose measurements as a description. All 19 grid tests passed after the fix, and both Chromium and WebKit identified and opened the Walking Commuter link by its accessible name in the final build. Chromium also showed and cleared the 3D hover marker in the final build.

All 465 authored assets passed the exact-revision release validator. This pass includes the corrected ceiling cassette fan-coil validator. The final React suite passed 572 tests across 65 files and skipped one opt-in check. The Staffage React TypeScript project passes after resolving the shared React type declarations through the workspace install. The repository-native creation of build capacity rejected the inconsistent capacity format and task kernel, as recorded under blocker g1-m03-450. The authorized fallback ran the release Vite pipeline with the strict per-asset proofs from the current revision.

The verified GitHub Pages working folder at `/Users/ueli/Documents/staffage.semio-tech.com` contains 2,911 release files and 212,626,035 bytes. The publisher compared each staged file with the final candidate and replaced stale generated files. The final entry is 1,958,412 bytes decoded and 711,890 bytes under local gzip. The release remains in the working folder for the owner to commit and push.

Physical device testing and browser performance over production networking remain unverified. Export format coverage is verified for the named workflows above. The separate export ticket records encoder-level options and format limitations.
