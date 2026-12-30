# IFC viewport latency on the staged r101 checkout

The exact r101 Pages checkout ran the official `beam-curved-i-shape-tessellated.ifc` geometry fixture (356,818 bytes) under Chromium at 1280 × 900. The capacity gate admitted the run after the host had enough memory. Receipt `20261228T041722378Z-60782-qn1i28` exited successfully.

| Interval | Samples | Median | Maximum |
| --- | ---: | ---: | ---: |
| Upload initiation to Ready and completed observed canvas frame | 3 | 915.59 ms | 950.11 ms |
| Orbit event to observed completed canvas frame | 36 | 33.20 ms | 50.00 ms |

One full reload and 12 orbits warmed up the benchmark before retention. [The runner](./ifc-frame-publication-benchmark.mjs) observes paint via the real viewport’s direct `fill` and composited `drawImage`, uses the next animation-frame callback and requires the pending-frame controls to finish. It fences observations before each timed action. Upload timing also includes the automation transfer and readiness polling. The observed draw time does not establish screen presentation, progress on larger exchange models, peak memory or latency on other devices. The [measurement audit](./ifc-frame-publication-benchmark-audit.md) states the additional instrumentation those claims would require.

The optional large-viewport benchmark now accepts `--large`. It reuses the tested 16-occurrence tessellated fixture with 129,792 expected triangles and requires the offscreen composite path before retaining completed-draw timing. The request `20261228T044301151Z-9681-qtmwc7` remained in the machine capacity queue for more than 13 minutes and was cancelled before launch to preserve the browser acceptance queue. The large-frame regression still ran under exact r104 acceptance and verified output, cancellation and continued interaction. Large-frame latency remains unmeasured.
