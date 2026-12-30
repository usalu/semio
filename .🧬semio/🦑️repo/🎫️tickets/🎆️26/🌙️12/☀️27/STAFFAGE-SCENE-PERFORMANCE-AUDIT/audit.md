# Staffage scene performance audit

The prioritized bottlenecks below are source-based hypotheses, not measured 10–100 placement results.

1. `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🧪️playground/🖼️stage/🟦️.tsx:112` subscribes the full stage to the shared clock, and `:208` maps every placement on each tick, computing its position and heading and creating fresh props and callbacks. `📍️placed/🟦️.tsx:133` uses `liveness: "always"` for non-preview placements. Profile React commits and per-figure drawing at 10, 50 and 100 moving distinct assets on handheld hardware, then separate time-driven transforms from the stage-wide React render and enforce a visible-figure budget where consistent with playback semantics.
2. Scene import and load should be measured independently of animation: the playground and timeline render per-placement controls and data, while the initial drawing/export needs asset data. Inspect the scene loading pipeline in `🧪️playground/🟦️.tsx` and its render loops before changing cache policy; test repeated and distinct assets separately, cold and warm caches, section and plan. Measure first usable frame, long tasks, memory, input latency, DOM size and frame-time percentiles. Real handheld devices are needed for thermal and memory evidence.

Existing release evidence: the optimized overview did not request the 448 kB alternate-style index during the first three seconds; opening an asset detail requested it. Earlier one-figure walkthroughs at 390×844 passed both Chromium and WebKit. Neither proves scene scalability.

`probe.cjs` is an attempted 10/100 setup on the local Pages checkout, Chrome headless, 390×844, reduced motion. Both runs reported ~60.5 requestAnimationFrame callbacks/s and a 16.8 ms maximum gap after a five-second wait, but only one `[data-placement]` element existed in each run, so these numbers measure a one-placement scene and cannot be used as evidence for scale. Investigate fixture injection before rerunning; do not infer handheld performance from headless desktop. The loopback server was stopped.

## Verified static scene scale

`probe.cjs` now creates the scene through the UI: it places Walking Commuter and invokes Duplicate repeatedly, asserting the exact `[data-placement]` count before each measurement. Chrome headless on this Mac, local Pages checkout, 390×844, reduced motion, three-second requestAnimationFrame sample after one second settling:

| Placements | DOM elements | Animation callbacks/s | Maximum callback gap |
| --- | ---: | ---: | ---: |
| 10 | 6,787 | 60.27 | 16.8 ms |
| 50 | 17,147 | 60.65 | 16.8 ms |
| 100 | 30,097 | 60.39 | 16.8 ms |

DOM grew by approximately 259 elements per additional placement between 10 and 100. The static idle sample shows no dropped frame in this desktop run, but does not measure active playback, load time, input latency, varied assets or physical handheld devices. The initial failed fixture injection above is superseded by this UI-driven measurement. Server stopped after the run.
