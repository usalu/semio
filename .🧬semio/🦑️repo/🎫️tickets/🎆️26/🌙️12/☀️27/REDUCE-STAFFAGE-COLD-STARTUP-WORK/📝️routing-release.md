# Staffage routing startup release

Routing now reads viewpoint keys and shared flow timing without reaching the full drawing pipeline. Thermal environment defaults use a leaf resolver shared with catalog validation. The timeline environment API remains available to thermal and transport consumers.

The release attribution comparison moved the full viewpoint and drawing pipeline modules outside the static entry closure while keeping both available in the bundle. The entry shrank from 1,531,572 to 1,506,314 bytes before the release builder replaced deferred payload markers. The release builder then stopped treating the export-only Staffage barrel as an import-time side effect. A controlled Vite comparison isolated that policy as the cause of the validator hoist. The real bundle now places the strict validator in a lazy chunk, for a 1,350,966-byte entry before deferred payload replacement. Final gzip entry size went from 658,008 to 595,551 bytes as measured by the publisher. Evaluation and structural drawing still appear in the initial graph.

| Cold phone route | Previous release | Final candidate | Compressed JavaScript, previous → candidate |
| --- | ---: | ---: | ---: |
| Overview category link | 4.641 s | 4.016 s | 659,783 → 597,357 B |
| Walking Commuter export control | 8.615 s | 8.223 s | 921,711 → 869,632 B |
| Playground floor plan canvas | 5.123 s | 5.021 s | 723,515 → 675,567 B |

Three Chromium samples per route used fresh 390 × 844 phone contexts, 150 ms latency, 1.6 Mbps download throttle, 4× CPU throttle and real gzip. The graph and transfer reduction establish the entry improvement independently of the timing.

All 65 React suites finished with 591 passing tests and one skipped test before the release-only barrel configuration changed. The React typecheck passed. A shared-source run during the thermal edit caught missing timeline exports. The corrected source passed all 14 affected figure-render and flow-download tests, then the full suite. Exact asset revision checks covered 465 authored documents. The final release builder and static asset verifier accepted 2,935 files and 21 overview symbol groups. All 45 CSS resources that Vite expected to resolve at runtime were present in the resulting site.

Chromium and WebKit verified catalog intent and Data Saver. WebKit also recovered from an injected first-request failure of the phone route. The Chromium touch playground verified the curved path, quick and configurable exports, keyboard and touch placement menus, plan style and changing exported video frames.

The direct Walking Commuter model came up at 390 and 1,440 CSS pixels in Chromium and WebKit with WebGL2 and responded to the keyboard camera shortcut. In a separate throttled Chromium trial of the final candidate, asset controls were available at 7.192 s, the model stage appeared at 7.294 s, and the first prepared model frame was ready at 22.117 s. The corresponding previous trial measured 7.499 s, 7.594 s and 22.133 s. Model startup transferred 1,062,540 encoded JavaScript bytes, down from 1,113,592, while model preparation time remained the dominant cost. These single model trials diagnose the stage where time is spent and do not establish a timing improvement.

## Combined catalog, routing and model candidate

The next candidate leaves the full catalog manifest, asset document index, structural solver and evaluation outside the static entry. The entry transfers 256,890 JavaScript bytes on a cold phone overview. Chromium verified the German category links, keyboard manifest warming, and Data Saver. WebKit verified phone catalog activation and recovery from a failed chunk. Firefox exercised four routes at 320, 768 and 1,440 CSS pixels. The touch playground again passed the real downloads and video-frame checks.

| Cold phone route | Staged barrel candidate | Combined candidate |
| --- | ---: | ---: |
| Overview category link | 4.016 s | 2.168 s |
| Walking Commuter export control | 8.223 s | 9.896 s |
| Playground floor plan canvas | 5.021 s | 4.115 s |

The direct-asset waterfall explains the regression. In the combined candidate the entry finished at 1.868 s and the full manifest at 5.304 s. The asset index followed the manifest, and the Walking Commuter payload started at 5.673 s and finished at 7.864 s. In the staged comparator the payload started at 3.846 s and finished at 6.349 s. The next candidate must start the asset work in parallel with the full manifest.

Preparing the requested 3D scale reduced the throttled time from mounting the stage to the first ready model from 14.823 to 5.173 seconds. The candidate reached its first ready model at 13.769 seconds. Chromium also switched from 1:100 to 1:50 and back while preserving the plan camera at phone and desktop sizes. Four older React tests reported failures because they inspected model-scale choices before asynchronous preparation finished. The release remains pending while those tests and the direct route are addressed.

## Sealed release

Direct asset navigation now starts the bundled asset index and document alongside the manifest while preserving the custom-source loading contract. A real Chromium test held the manifest response, observed the Bicycle asset request, and then released the manifest and verified the asset title. The throttled request trace confirmed the Walking Commuter payload started at 3.516 s during manifest transfer and ended at 6.699 s. The remaining direct-detail timing is sensitive to bandwidth sharing and preparing the viewer after data arrives.

The focused model now builds the selected scale and mode at the same fidelity as the matching scene in the full model. Browser exercise verified a body-to-thermal mode change, scale switches and camera controls. The ready callback runs after the stage applies the requested scene and preserved camera. Full model and scene exports retain their multi-scale and multi-mode behavior. The final TypeScript check passed. All 65 React suites finished with 605 passing tests and one skipped test. The serial run resolved the earlier worker exits.

The independent two-asset recording test confirmed the MP4 duration fix and decoded both formats and the PNG sequences. The one-second clip measured 1.069 s in MP4 and 1.006 s in WebM. The two-second clip measured 2.101 s in MP4 and 2.004 s in WebM. These are decoded media durations, with WebM and browser MP4 timing subject to MediaRecorder scheduling.

| Cold phone route | Before the phone startup split | Sealed release | Compressed JavaScript, before → sealed |
| --- | ---: | ---: | ---: |
| Overview category link | 5.085 s | 2.185 s | 685,804 → 257,061 B |
| Walking Commuter export control | 8.755 s | 8.734 s | 923,349 → 870,116 B |
| Playground floor plan canvas | 5.421 s | 4.176 s | 731,860 → 475,462 B |

Each value is the median of three fresh Chromium phone contexts with the fixed network and CPU profile above. A single corresponding 3D model trial reached the first ready frame at 8.925 s, down from 22.117 s in the prior staged comparator. Its renderer stage appeared at 7.380 s, leaving 1.545 s between stage appearance and first ready frame. Unthrottled Chromium and WebKit rendered the model at both 390 and 1,440 CSS pixels and exercised asynchronous mode or scale changes.

Chromium and WebKit exercised export controls and the placement context menu at 320 × 568, 844 × 390, 768 × 1,024, 1,024 × 768 and 2,560 × 1,440. The checks verified that menus stayed within the viewport, keyboard focus returned to the placement, and pages had no horizontal document overflow. The release browser checks also covered curves, phases, plan styles, quick and configurable exports, and chunk recovery. Firefox loaded the sealed 3D model with WebGL2 at 320, 768 and 1,440 CSS pixels. Chromium with WebGL disabled loaded the software renderer and operated the model camera at 390 and 1,440 CSS pixels.

Verified the final release package, all 465 authored asset revision proofs, and 21 overview symbol groups. The static entry is 914,471 bytes raw and 255,835 bytes gzip using the publisher’s compression. The staged Pages checkout contains 2,939 byte-verified release files and 40 superseded build files were removed. The checkout owner handles Git publication. Physical-device and deployed CDN measurements remain open.
