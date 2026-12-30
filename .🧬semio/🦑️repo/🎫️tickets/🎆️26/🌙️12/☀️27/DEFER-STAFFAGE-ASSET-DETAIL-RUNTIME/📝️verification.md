# Asset detail startup

The staged release loaded the full asset viewer runtime while opening a phone category. The browser regression found one request for that runtime before any asset was selected. The new route gate keeps passive previews available and loads the full viewer and inspectors from a separate module. Direct links start loading the selected asset and the viewer before mounting. A reader opening an asset from the catalog also starts both loads. The export control retains its separate loader.

The prototype and static browser checks passed in Chromium and WebKit. Opening the category kept the full viewer runtime unloaded. Hover warmed it without opening the asset. Data Saver deferred the same request until the reader opened the asset. The selected asset mounted after one viewer request in each case. The five focused React suites passed 41 tests, including phone routes, direct asset navigation, asset section behavior, localized tags and intent handling.

The release probes also exercise recovery after a real HTTP error on the viewer module. They serve the generated Pages fallback document at the recovery address and check that the original asset URL and viewer are restored. Before the fix WebKit restored the address but reused its failed module request. The release HTML now identifies the original viewer chunk, and the recovered page requests it with a fresh URL. With the fix, Chromium and WebKit reopened the asset after a single recovery navigation. Both browsers also recovered after a sustained HTTP 503 once the reader selected Try again.

The repo feature runner failed before executing the recovery adapter because the installed capacity ledger reader and sealed task kernel are inconsistent (g1-m03-460). The direct Vitest wrapper ran the seven authored adapter cases and compared each with its existing Chromium oracle. All seven passed.

The first static detail candidate lowered the overview's initial JavaScript from 1,958,412 to 1,858,893 decoded bytes and from 711,890 to 682,244 bytes under local gzip. In three fresh Chromium samples at 390 × 844 and 4× CPU throttling, the median overview readiness was 574 ms for the staged version and 536 ms for the candidate. Direct asset readiness was 2,466 ms and 2,564 ms, respectively. The floor-plan sample had lower script volume (3,842,311 to 3,778,339 decoded bytes) and slower readiness (844 to 1,224 ms median). These measurements preceded the final recovery and scene changes. They used local HTTP and did not measure production network transport or physical handheld hardware.

The individual animation export prototype was verified in Chromium and WebKit on the Walking Commuter. Both browsers exported 0.2–0.8 seconds at 8 fps as GLB and FBX using a worker per job. The GLB animation accessors and Three.js FBX reader each reported the expected 0.6 seconds.

The full React suite passed 577 tests across 65 files and skipped one opt-in check. The React typecheck is clean. Aligning the site's React type paths removed the duplicate React declarations from its broader typecheck. Twelve diagnostics remained in the separate fleet's shared artifact and Cargo cache modules during the last site typecheck, with no Staffage diagnostics.

## Integrated release

The verified build is staged in `/Users/ueli/Documents/staffage.semio-tech.com` for the owner to commit and push. The publisher compared each of its 2,918 files with the static candidate and removed replaced generated files. The release totals 213,133,805 bytes. The decoded JavaScript entry is 1,861,097 bytes and its local gzip estimate is 682,888 bytes. All 465 authored assets passed exact-revision validation.

At 390 × 844, final Chromium and WebKit runs verified curved movement, multiple clip phases, Goofy floor-plan styling, placement and waypoint menus, SVG, vector PDF, DXF, DWG, animated and still GLB and FBX, MP4, WebM and PNG sequence ZIP. Both engines independently read the requested 0.6-second individual asset GLB and FBX after worker encoding, restored concurrent favorite edits from IndexedDB, and recovered from an initial viewer HTTP failure. Chromium also moved a placement along both floor-plan axes through actual touch events in emulation and displayed the 3D hover indicator separately from selection. Installed Firefox 162.0.2 rendered the overview, all-assets page, Agave detail and floor plan from the staged folder at 320, 768 and 1440 px without overflow or console errors. The catalog and collections keyboard and touch audit is recorded in the interaction accessibility ticket.

Active playback in Chromium used the same three-second fixture before and after the planar rendering changes at 390 × 844. Route positions advanced and placement controls retained their DOM identity throughout.

| View | Placements | Staged baseline | Final release |
| --- | ---: | ---: | ---: |
| Elevation | 10 | 59.5 fps | 60.3 fps |
| Elevation | 50 | 11.0 fps | 46.7 fps |
| Elevation | 100 | 6.0 fps | 45.9 fps |
| Floor plan | 10 | 60.2 fps | 60.1 fps |
| Floor plan | 50 | 15.2 fps | 53.7 fps |
| Floor plan | 100 | 7.1 fps | 44.2 fps |

At 100 placements the 95th-percentile frame gap was 50 ms in elevation and 66.6 ms in plan. These runs used desktop Chromium with a mobile viewport. Physical devices and actual deployment networking remain unverified.
