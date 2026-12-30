# Mixed Staffage movement phases

Automatic routes use authored root movement independently for each phase. A phase with incompatible or missing travel uses the selected constant speed over its portion of the route. Other phases keep their authored idle and acceleration. The localized inspector identifies the starting percentage of any phase that uses this fallback. Exact distance anchors and manual timing remain available.

When a non-repeating clip covers its exact distance, the whole clip plays. The actor can remain at the endpoint while the clip performs its closing action. The City Car reaches the last waypoint, parks, and opens its tailgate while staying in place.

## Verification

- The mixed-phase regression first measured 2 m of movement after 0.4 s despite the source City Car clip idling at that time. The corrected test checks the authored first phase against the asset sampler, the linear fallback and clip switch at the boundary, and the baked track with Three.js interpolation.
- The terminal-clip regression first found the parking clip clamped at about 4 s before the tailgate opened. It now checks the terminal position and the 6.5 s clip query, and verifies that the window runs through all 9 s of authored clip time.
- Local Chromium and WebKit checks use the real City Car and inspector. At 390 px and 1,440 px they check the visible fallback, authored idle, movement, and final stationary clip. The two browsers' playground JSON exports independently show a 100° difference between the closed and open tailgate rotation keys.
- All 465 catalog proofs matched their exact authored revisions. The repo test runner exited 75 before running the targeted file due to its capacity-ledger format mismatch. The same checked-in test configuration ran through native Vitest, and the existing blocker was confirmed.
- During verification, the shared timeline source reverted to its prior contents. The five missing hunks were recovered from a cached local development source map and compared before reapplication. The writer of the earlier version is unknown. The fleet issue is recorded in blocker `g1-m03-491`.

## Combined Pages release

- The stage and 3D export caller also lost changes during the shared-worktree update and were independently recovered by their owners. The provisional build did not go to the Pages checkout. The final package was built from the recovered source and checked against the captured timeline, touch resolver, stage, and 3D export caller before staging.
- Chromium and WebKit verified real mixed-route controls and the 100° tailgate rotation in the staged artifact. Their touch-selection checks passed at 390 and 768 CSS pixels. A separate Chromium CDP test delivered trusted pointer events on the floor plan and dragged only the chosen actor at both widths. The synthetic pointer test also covered gesture cancellation and a competing touch.
- Three.js independently read the staged City Car GLB and FBX exports in both browser engines. Each format had 86,164 triangles with the authored geometry setting and 223,802 with fine geometry. Quick export retained authored geometry, JSON excluded the fine control, and canceling preparation produced no download.
- The staged Chromium touchscreen composition exported SVG, PDF, DXF, DWG, GLB and FBX, decoded changing MP4 and WebM video frames, and checked a PNG sequence. Firefox checked the overview, all-assets page, asset detail and floor plan at 320, 768 and 1,440 CSS pixels with zero page errors or document overflow.
- ezdwg independently reopened a two-placement DWG downloaded from the newly staged site. It decoded metre units, body and detail layers, 140 entities, and two spatially separated groups of geometry. [DWG readback evidence](../STAFFAGE-EXPORT-COVERAGE-AUDIT/audit.md)
- The release contains 21 overview symbol groups. Desktop overview, phone catalog and browse modules stay outside the initial script closure. The initial script is 928,682 bytes raw and 258,028 bytes gzip under the publisher's compression.
- The publisher byte-verified 2,941 release files in the local Staffage Pages checkout and removed 39 superseded generated files. The longest staged path is 125 UTF-16 code units. The checkout owner handles the Git commit and push. Physical-device and deployed Pages verification remain open.
- After recovery, the React typecheck and a 63-test focused run passed. The isolated full run on the advancing shared worktree reported 646 passes, one skip and one failure because the next performance ticket had added a manifest watch after release capture. The updated watch assertion passed the separate eight-test catalog payload run. A clean full-suite run against an isolated release snapshot remains unverified.
