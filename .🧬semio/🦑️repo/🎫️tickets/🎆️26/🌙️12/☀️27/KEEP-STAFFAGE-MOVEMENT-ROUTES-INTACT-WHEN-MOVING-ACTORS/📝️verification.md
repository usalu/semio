# Moving an actor with a route

The floor plan moves the actor's anchor and all waypoints by the same bounded offset. Pointer, keyboard and inspector share the same ground bounds. The actor, curve and waypoint handles preview the bounded translation during a pointer drag. Releasing commits one edit. Undo restores the whole original route.

A drag computes its translation from the actor's position at pointer-down. This keeps the pointer offset independent of the current timeline position when it is released. The scene's existing phase settings and authored motion speed are preserved.

The timeline length, track duration, phase marker placement and inspector use the playback sampler's duration. Phase controls still edit a percentage of the route. An authored start from rest can delay when that position is reached. The inspector and timeline pause controls capture the active phase and clip time. Manual timing continues to advance the route even if its clip is held.

The 3D clip bake reduces a looping offset to one clip cycle before it enumerates keyframes. This retains sampling precision for very large offsets and avoids iterating through cycle indices beyond JavaScript's safe integer range.

The figure's projected root is removed from the planar export anchor before the route position is applied. Front elevation projects depth horizontally, so the live, SVG and PDF front views use the same zero forward-root correction as CAD. Raster animation uses the same SVG composition at each frame.

## Verification

- The placement regression first failed because the origin advanced from 3 m to 4 m when the farthest waypoint allowed 0.25 m of travel. It now checks the origin, the entire translated route, inspector movement, settings, URL round trip and undo.
- The timeline regression first failed because the marker claimed the City Car covered its first 3 m in 0.6 s despite an authored idle through 0.8 s. The regression checks the displayed marker against the catalog clip sampler and keeps the distance control at 25%.
- The 3D baking regression first failed when an offset of 2⁵² seconds lost a quarter-second key. Three.js now independently samples the baked and original tracks at matching cycle times. A second check covers a 10⁹⁹-second loop offset.
- The front-elevation regression measured a spurious −10 m forward-axis offset in the live drawing. It now checks both the live drawing data and the exported SVG anchor for the same advancing City Car.
- The native focused suite passed 26 tests across the placement, route playback and timeline gesture suites.
- Live-source browser checks passed with a desktop mouse in Chromium and WebKit and with Chromium touch input at 390 CSS pixels. The drag preview matched the final 0.65 m forward and 0.25 m sideways translation. Undo restored both waypoints. City Car stayed at its anchor through 0.4 s, moved by 1.2 s, and stayed at that position while its clip was paused and the global timeline moved to zero. Resuming returned it to the playhead.
- The repo test runner exited 75 before running tests because the installed binary expects capacity ledger format 10 while the live ledger uses 11. Verification used the workspace's native test runner under the requested fallback.
- All 465 release catalog proofs were generated and matched exact source revisions.

## Static release

- Chromium and WebKit checked the final route preview, placement drag, exact preview-to-drop translation, undo and authored idle and pause behavior. Chromium simulated a 390 px touchscreen. The 3D overlay showed 129 sampled points at 390 px and 1,200 px, followed camera and viewport changes, and cleared on deselection.
- The final Chromium touch composition probe exercised a second clip phase and a styled floor plan. It downloaded SVG, PDF, DXF, DWG, GLB and FBX and independently decoded changing MP4 and WebM frames. It also checked the PNG sequence and recorded zero page errors. Both browser engines downloaded the full-scene quick JSON and correctly named the 0.4 s detailed JSON interval after switching from Forces.
- Firefox verified overview, browse, asset details and the floor plan at 320, 768 and 1,440 CSS pixels with zero page errors or document overflow.
- The release contains 21 overview symbol groups. Desktop overview, phone catalog and browse modules stay outside the initial script closure. The initial script is 927,733 bytes raw and 257,732 bytes gzip under the publisher's compression. The final direct 3D Walking Commuter route showed its first model frame at 9.25 s in one Chromium run with a 390 px viewport, 4× CPU throttling, 150 ms latency and 200,000 bytes/s download throughput. Deployed Pages and physical-device performance remain unverified.
- The local GitHub Pages checkout contains 2,939 byte-verified release files. The publisher removed 39 superseded generated files and preserved the Git checkout for the owner's commit and push.
- The final React typecheck passed. The full React suite passed 639 tests across 70 files with one skipped test.
