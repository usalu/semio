# Staffage phone startup verification

The phone overview loads a small route index. The desktop grid and live friezes have their own entry point, and the phone catalog and asset routes load when needed. Desktop and direct asset routes start loading their code alongside the catalog work. The phone route retains scroll restoration when a deferred list finishes mounting.

The baseline browser probe detected the desktop preview runtime in the cold phone entry. Chromium and WebKit prototype checks subsequently showed zero desktop and catalog route requests on the phone overview. Hover issued one catalog request without opening the page. With Data Saver enabled, clicking the category issued the first catalog request.

Overview drawings are served as same-origin SVG sheets. Phones request the compact elevation sheet. Desktop keeps the full set of first frames and live replacement geometry, using a small inline span index for scale and layout. The custom-source and cross-document validation calls now load through an asynchronous boundary. Bundle attribution still found the core validator reachable through shared air and environment imports. That remaining startup cost is tracked separately.

## Release measurements

Each value is the median of three fresh Chromium phone contexts at 390 × 844, with real gzip, 150 ms latency, 1.6 Mbps download bandwidth, and 4× CPU throttling.

| Route and ready condition | Previous | Candidate | Startup JavaScript transferred, previous → candidate |
| --- | ---: | ---: | ---: |
| Overview category link | 5.085 s | 4.641 s | 685,804 → 659,783 B |
| Walking Commuter export control | 8.755 s | 8.615 s | 923,349 → 921,711 B |
| Playground floor plan canvas | 5.421 s | 5.123 s | 731,860 → 723,515 B |

The compressed document transfer dropped from 100,468 to 4,897 bytes. The separately cached phone artwork is 52,536 bytes raw and 15,691 bytes gzip. The release chunk graph proves that the desktop overview, phone route, and browse implementation are outside the entry’s static import graph. The staged-sheet verifier checked all 21 symbol groups.

Chromium and WebKit each verified zero desktop chunk requests from the phone overview, one phone catalog chunk request initiated by hover or navigation depending on Data Saver, and compact-only overview artwork. A WebKit proxy that rejected the first phone or desktop route chunk verified one recovery and restoration of the destination in both cases. Installed Firefox 162.0.2 exercised the overview, all assets, Agave and playground plan at 320, 768 and 1,440 CSS pixels with zero script errors and no horizontal document overflow. The touch Chromium playground smoke test verified curved movement, a second motion phase, the requested drawing styles, SVG/PDF/DXF/DWG/GLB/FBX downloads, and decoded changing video frames.

Five focused React suites passed 74 tests after the route split. The React typecheck passed before the next shared changes. The verified release builder used exact-revision proofs for all 465 authored assets. The known repo capacity ledger failure required the authorized native fallback, which preserves the same release validation inputs. The first parallel full React suite reached 552 passing tests and one skipped test before two workers exited unexpectedly. The serial retry ran against a newer shared-source revision and was stopped after a targeted run reproduced missing thermal environment exports in that revision. Those edits were made after this candidate was built. The next integration ticket tracks their fix and the full-suite rerun.

Verified 2,929 release files after staging in `/Users/ueli/Documents/staffage.semio-tech.com` and removed 22 superseded build files. The owner handles Git publication.

These timings use a local compressed server and browser emulation. Production CDN timing and physical phones remain to be verified after deployment.
