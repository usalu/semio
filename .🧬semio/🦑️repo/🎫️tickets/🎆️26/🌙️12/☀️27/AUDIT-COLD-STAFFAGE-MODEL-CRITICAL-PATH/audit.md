# Cold direct-model critical path

This is a read-only audit of the sealed warm-volume package, using the exact staged site, walking-commuter, 1:100, phone viewport, Chromium with 4× CPU throttling, 150 ms latency and 200,000 B/s. `profile.cjs <origin>` reproduces the capture with Chrome DevTools CPU sampling, resource timings and visible stage-phase transitions. CPU sampling adds overhead; phase changes are observed DOM events rather than instrumented function boundaries. Two captures are insufficient to establish a performance distribution or a cross-browser timing claim.

| Event | Staged repeat | Other exact capture |
| --- | ---: | ---: |
| Selected volume fetch initiated | 5,022 ms | 5,121 ms |
| Request transmitted | 5,275 ms | 5,350 ms |
| Volume response completed, 41,969 encoded bytes | 6,114 ms | 6,196 ms |
| Tessellation phase first reported | 6,647 ms | 6,827 ms |
| Feature-edge phase first reported | 6,938 ms | 7,267 ms |
| Scene preparation first reported | 7,085 ms | 7,379 ms |
| Ready | 7,674 ms | 8,115 ms |

The staged repeat spends about 533 ms after the response before tessellation, then 291 ms in tessellation, 147 ms in feature-edge preparation and 589 ms between scene-preparation and ready. The second capture also shows scene preparation as the largest named post-response phase (736 ms). The actual work inside each interval is not isolated by the phase labels, so these numbers must not be interpreted as exact function durations.

The largest identifiable main-thread hotspot in both post-response profiles was exact posed-vertex bounds calculation: the packaged `Nt` and `bt` functions correspond to `boundsOf` and `posedPositions` in `🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🎞️frame/🟦️.ts`. Their sampled self times totalled about 219 ms in the staged repeat and 247 ms in the other capture. The remaining samples include precise arithmetic, model evaluation and garbage collection; samples are estimates, not wall-clock spans. This profile does not quantify worker work or GPU execution.

The narrowly actionable next scope is initial viewer configuration and camera fitting. `ModelViewer.setDocument` builds the scene, loads the backend and fits once before emitting ready; `ModelStage.#applyLook(true)` subsequently selects the pose or animation and the scene. The pose path calls `fit` explicitly, the animation path fits when animation framing is enabled, and `setScene` fits again. Each fit can traverse transformed vertices; animation framing can visit multiple keyed times. A single atomic initial configuration that applies the intended scene, pose or animation, variant and preset before one final fit could remove redundant scans on every supported browser/backend without lowering geometry quality. This requires maintaining camera carry-over, scene and animation framing, ready-event ordering, announcements, cancellation, picking and resize behavior. Establish the exact fit count with instrumentation and compare final bounds/camera against the current implementation and an independent geometry oracle for rigid and skinned poses, animated clips, multiple scenes and aspect ratios; then repeat the exact-package cold and warm profiles. No speedup is promised until that experiment runs.

The staged request trace also shows five compressed rendition modules starting around 6,020 ms and completing between 6,474 and 6,902 ms. Decoding confirms they are rendition documents; `Viewer` calls `useStyleLoading` for an interactive viewer, which starts all listed renditions. Their combined encoded response size is 99,785 bytes. They overlap model preparation, but this capture does not prove they delay readiness. A separate on-demand style-loading experiment could reduce cold transfer, provided style availability, selection, progress, retry and cancellation remain correct; it should be measured independently of camera fitting.

The paired unprofiled workload in the earlier ticket measured first-ready medians 7,821 ms before and 7,666 ms after early volume initiation. It also showed the fetch started earlier at the API boundary but queued longer, with no established earlier wire transfer. The current audit therefore prioritizes the measured post-response CPU/scene path rather than assuming a network win.
