# Timeline placement actions

Each track has a 44 × 44 CSS-pixel action button. The same menu opens from right-click, ContextMenu or Shift+F10. It exposes the track start and end, duplicate, and remove. Escape returns focus to the opener. Duplicating focuses the copy’s action button. Removing focuses the next track, the previous track when the last one is removed, or the track area when it becomes empty. Track names preserve their accessible text when visually truncated.

The selected track uses a stronger background and a heavier label. Hovering or focusing a track also changes its background. Track dragging and keyboard resizing retain their existing key handling.

## Verification

- The timeline gesture regression first failed to find a contextual menu. It now covers the keyboard, right-click and visible-button entry points, focus restoration, seeking, and dispatching duplicate and remove while leaving the timing edit callback untouched.
- The first real browser run found that seeking to a track at the exact end of a looping timeline returned to zero. The visible playhead now uses a closed time range for explicit seeks. The deterministic clock regression verifies the last frame and normal wrapping when playback advances.
- A focused run passed 68 tests across timeline gestures, playground tabs, route playback and placement dragging. After the clock correction, the deterministic clock and timeline gesture suites passed 21 tests.
- Chromium and WebKit exercised the visible action button, keyboard invocation, Escape, right-click, seeking, duplicate and remove on the running prototype at 390 and 1,440 CSS pixels. The button was 44 × 44 CSS pixels. Both engines reported a final playhead of 2.8 s and placed the native range thumb at its maximum with looping enabled.

## First packaged candidate

- The packaged timeline passed in Chromium and WebKit at 390 and 1,440 CSS pixels. The wait marker moved the playhead to the halfway anchor. The action clip advanced while the vehicle remained at that anchor. Timeline actions remained usable when right-clicking the wait marker.
- The packaged direct-detail probe blocked the attributed full manifest URL and reached a ready Walking Commuter model in phone English and desktop German in both engines. One asset request supplied the exact localized row. Up navigation loaded one manifest, and quick GLB export remained available with the manifest blocked. Three.js reopened its 12 scenes.
- In three sequential cold runs on a local gzip server at 390 CSS pixels with 4× CPU throttling, 150 ms latency and 200,000 bytes/s download throughput, median asset controls improved from 7.329 s to 6.422 s and median first ready model frame from 9.187 s to 8.288 s. Encoded JavaScript measured before ready decreased from 1,059,520 to 877,333 bytes. None of the candidate runs requested the full manifest before ready. [Startup benchmark](../STAFFAGE-MODEL-STARTUP-AUDIT/audit.md)
- All 465 catalog proofs matched their exact authored revisions. The package contains 21 overview symbol groups. Desktop overview, phone catalog and browse modules stay outside the initial script closure.
- The packaged Chromium and WebKit wait controls supported a custom duration and keyboard seeking. Independent Three.js decoding of City Car GLB and FBX samples showed the tailgate action playing while the vehicle remained at its route anchor. Bus samples also held the expected anchor. [Stationary action verification](../STAFFAGE-STATIONARY-ROUTE-ACTION-PHASES/verification.md)
- The Chromium touch composition exercised the styled floor plan and SVG, PDF, DXF, DWG, GLB and FBX exports. MP4 and WebM decoded with changing frames, and the PNG sequence was checked. Firefox verified overview, browse, direct detail and floor plan at 320, 768 and 1,440 CSS pixels with zero page errors or document overflow.
- The publisher byte-verified the first 2,941-file candidate in the local Staffage Pages checkout and removed 507 superseded generated files. The longest staged path is 125 UTF-16 code units. The checkout owner handles the Git commit and push. Physical-device and deployed Pages checks remain open.

## Catalog request corrections

The first full run passed 662 tests, skipped one and failed three. Two custom-catalog cases received a duplicate request when the shell and detail screen acquired the same selected asset. A mounted regression also reproduced duplicate acquisition when the bundled direct lookup fell back to the manifest. The shell now delegates custom catalog asset acquisition to the detail screen. Concurrent direct and ordinary requests each share one underlying job with cancellation scoped to active callers. The unchanged startup warming test passed in isolation and again in the focused gate.

The catalog, direct lookup, mounted fallback, startup and grid retry tests passed together (32 tests). TypeScript checking passed. [Direct lookup verification](../LOAD-STAFFAGE-DIRECT-DETAIL-WITHOUT-THE-CATALOG-MANIFEST/findings.md)

The second full run found one additional regression in delayed catalog findings. A background check continued after its reader left because its signal was bound to the shared acquisition rather than the reader. A single reader now keeps its original validation signal, and concurrent readers cancel the shared check only when the last one leaves. The focused run passed 56 tests with the opt-in long catalog check skipped. In the packaged Chromium recovery check, the first asset request failed, the static recovery URL served the packaged 404 document with status 404, and the second request reached the ready model. The probe observed one manifest request.

The repository project query reported that this checkout had no sealed project graph. The release and verification used the authorized local build and test fallback.

## Pages package staged

- The final React suite passed 668 tests across 76 files. The repository marks its all-authored-archive loader check as opt-in at the long test level, so that one check was skipped. The package used 465 verified, revision-bound asset proofs. TypeScript checking passed.
- The final packaged normal direct-detail probe passed on phone English and desktop German in Chromium and WebKit. It requested one asset and zero full manifests before ready. Up navigation loaded one manifest, and an independent Three.js reader reopened all 12 GLB scenes with the manifest blocked.
- Chromium and WebKit passed the timeline menu, wait action, inclusive terminal seek and focus checks at 390 and 1,440 CSS pixels. The menu trigger measured 44 × 44 CSS pixels. The separate inspector probe also verified a custom wait duration and keyboard seek in both browsers.
- Chromium and WebKit kept all Style and Drawing scale options inside the viewport at 320 CSS pixels and accepted touch selection in English and German. At 1,440 CSS pixels, both groups accepted arrow keys and moved focus with the selection. [Scene settings verification](../FIT-STAFFAGE-SCENE-SETTINGS-ON-NARROW-PHONES/verification.md)
- The final Chromium touch composition downloaded SVG, PDF, DXF, DWG, GLB and FBX. Independent browser decoders observed changing frames in WebM and MP4, and the PNG sequence was checked. Firefox verified overview, browse, direct detail and the floor plan at 320, 768 and 1,440 CSS pixels without document overflow or page errors.
- The publisher byte-verified 2,941 build files in the local Staffage Pages checkout, totaling 213,826,858 bytes, and removed 38 superseded files from the earlier staged candidate. The longest staged path remains 125 UTF-16 code units. The checkout owner handles the Git commit and push. Physical-device and deployed Pages verification remain open.

The final package also reached the ready model after an injected asset request failure. Four repeat Chromium traces showed one aborted request and one successful request following navigation to the packaged 404 response, with one manifest request and no uncaught errors. An earlier run made one additional asset request and still reached the ready model. These checks simulated Pages' 404 response using the shipped file.
