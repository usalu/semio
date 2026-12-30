# Direct 3D route drawing and initial fit release

The candidate will include direct 3D route drawing, identified phase insertion, authored cyclist braking and the single-fit viewer initialization. The reference Pages checkout uses `🌐️-DGkCR7Ag.js`, with 5,270 verified files. Rechecking its exact authored catalog revisions yielded 465 unchanged validation proofs.

Verify path creation and cancellation in the actual 3D canvas, 2D and 3D round trip and clipping, scene/pose/animation selection, and camera preservation. The export, responsive layout and accessibility gates must pass before replacement. Public deployment and physical device checks still require separate evidence.

## Exact candidate

The sealed candidate contains 5,270 files totaling 335,069,154 bytes and starts from `🌐️-05cRNb2W.js`. Runtime checksums matched before and after the build. The static-entry closure check passed, all 21 external overview symbol groups resolved, and no deferred placeholders remained. React TypeScript checks passed, as did 719 enabled React tests and all 16 site tests. The default long catalog test remained gated.

The packaged Chromium and WebKit workflows preserved the existing Cyclist braking phase after insertion and editing of the earlier phase. Both recognized the selected braking phase as authored travel in the inspector. Three.js independently read the measurement from the exported GLB placement track, and the composed local root did not apply that translation a second time.

The first packaged camera differential produced pixel-identical standing views in Chromium and WebKit for Front and Perspective. Both engines reached ready with no page errors. The touch composition regression downloaded SVG, PDF, DXF, DWG, GLB, FBX and PNG sequence, and decoded changing frames in WebM and MP4.

Chromium and WebKit passed the 50-case layout matrix covering phone and tablet portrait/landscape and desktop. The initial benchmark was three cold Chromium pairs with 4× CPU slowdown, 150 ms latency and a 200,000 B/s download. Median first frame fell from 7,754 to 7,210 ms, with compressed model transport essentially constant at approximately 651 KB. Other verification was active during this run and the third candidate frame took 7,975 ms.

The quieter three-pair repeat finished after build, unit and responsive runs. Median first frame fell from 7,425 to 7,154 ms. Median controls appeared at 4,974 and 4,975 ms respectively. Chromium and WebKit also produced pixel-identical 390 CSS pixel perspective images against the staged reference. These measurements cover the tested machine, engine, pose and cameras.

Installed Firefox passed all 15 route/viewport checks at 320, 768 and 1,440 CSS pixels with zero page errors and WebGL2 model readiness.

The sealed Chromium and WebKit builds passed six direct-drawing workflows at 390, 768 and 1,440 CSS pixels. Keyboard and ground input added the expected path points, and Escape returned focus before switching back to Plan. Four additional phone/tablet cancellation workflows discarded drag, mixed touch and cancel without adding a point, then accepted a deliberate tap. Edge-on camera checks displayed the ground warning in both engines and did not add a waypoint.

The release was copied into the existing Staffage Pages checkout and verified byte-for-byte, with 46 older generated files removed. The checkout owner retains public deployment.

[Camera verification](../FIT-INITIAL-STAFFAGE-VIEWER-ONCE/results.md), [3D waypoint verification](../EDIT-STAFFAGE-MOVEMENT-WAYPOINTS-IN-3D-PLAYGROUND/verification.md), [phase insertion](../STAFFAGE-ROUTE-ANIMATION-PHASES/phase-insertion-verification.md), and [authored root travel](../STAFFAGE-NONUNIFORM-ROUTE-PLAYBACK/root-joint-verification.md).

The longest generated Pages path was 125 UTF-16 code units.
