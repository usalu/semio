# Completed IFC preview frame latency on R352 and R359

Managed runner `20261231T162921748Z-85940-vv2i8o` drove Chromium at 1280 × 900 in the order R352, R359, R359, R352. It checked the exact asset digest before and after each run. Its unchanged official IFC4.3 curved tessellated beam is 356,818 bytes with SHA-256 `aaf49fa0c33cb7d19d53b9d5f6e8a3f2d7c79356238eff3b973a10f2cfff0fd7`. Each run retained three uploads after warmup and 36 orbit actions, using the existing completed-frame observer.

| Release and run | Ready and completed draw median | Upload maximum | Orbit draw median | Orbit maximum |
| --- | ---: | ---: | ---: | ---: |
| R352 first | 1,183.12 ms | 1,350.55 ms | 33.30 ms | 33.90 ms |
| R359 first | 1,319.95 ms | 1,333.47 ms | 33.30 ms | 35.30 ms |
| R359 second | 1,550.78 ms | 1,917.89 ms | 33.90 ms | 38.40 ms |
| R352 last | 1,474.71 ms | 1,605.66 ms | 33.50 ms | 37.60 ms |

Both builds completed the preview and all measured orbits. The host was concurrently running release regression slices, and upload time includes automation transfer and readiness polling. The small runs and varying machine load do not establish an import regression or speedup, interactive latency for large models, or display presentation time. The current portable keyboard snap index work measures a separate algorithm. [Keyboard occlusion benchmark](ifc-keyboard-occlusion-bench.md)
