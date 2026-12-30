# Staffage timeline accessibility and export interoperability

The exact release candidate exposes overlapping detail clip events as separate controls. For Walking Commuter, both 0.150-second events can be individually tapped and focused, and both seek to that exact time. Chromium and WebKit passed the narrow 320 px layout, 768 px tablet layout and 1,440 px desktop layout with resize coverage.

City Car with a movement waypoint reproduced a broken 40 fps Playground GLB on the previous release. The sample grid and authored key times contained distinct doubles that encoded to the same float32 timestamp. Khronos Validator reported four non-increasing sampler input accessors, and Three.js independently found the duplicates. The shared GLB writer now selects one timestamp per encoded float32 value before sampling transforms. The 30 fps default was already valid.

The sealed candidate reproduced the change through the actual 40 fps advanced export in Chromium and WebKit. Both readers found strictly increasing timestamps, and Khronos reported zero errors. The 1.5071068-second animation moves the actor from z=2.45 to z=3.45.

The full React suite passed 727 tests from 83 files with one skipped. The site passed 30 tests from 3 files. Framework GLB tests passed 55 and React typechecking was clean. Repo MCP live tests reached an installed ledger reader that supports format 10 while the workspace uses format 11. Native tests supplied release evidence.

The release passed 50 responsive Chromium/WebKit cases, 15 Firefox cases, and 12 model preloading cases. Each browser in the Chromium/WebKit scene suite authored a curved route with a phase, changed style, and produced SVG, PDF, DXF, DWG, GLB, FBX, MP4, WebM and PNG sequence downloads. The package verified all 465 authored revisions and their ten model head indexes.

The publisher staged and byte-verified 5,280 files totaling 335,105,343 bytes in the Pages checkout. The HTML selects entry `🌐️-BbADiBka.js`. It removed 48 replaced generated files. Repository publication remains with the checkout owner. The mobile sizes were tested in browser viewports and touch emulation. Physical phones and tablets were unavailable for this release.
