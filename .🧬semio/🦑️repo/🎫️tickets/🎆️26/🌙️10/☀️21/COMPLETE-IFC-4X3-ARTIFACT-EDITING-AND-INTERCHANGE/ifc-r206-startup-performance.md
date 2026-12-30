# R206 browser startup timing

Exact R206 inventory `8674cbc2ae2f5ee077e1588c3954d4602c8af8704975c29411210c9a38f216c1` was verified before serving the eight compiled payloads on loopback. Chromium 156.0.8078.4 ran five fresh contexts with its HTTP cache disabled at each CPU setting. Each trial measured from an explicit English preference to the displayed editor, then from the sample open action to an enabled PNG control and a visibly nonempty canvas.

| Chromium CPU rate | Editor activation median | Sample-to-visible median | Bundle transfer |
| --- | ---: | ---: | ---: |
| 1× | 45.3 ms | 62.3 ms | 559,558 bytes |
| 4× slowdown | 98.7 ms | 105.3 ms | 559,558 bytes |

The largest trial recorded 79.0 ms activation and 86.6 ms sample-to-visible at 1×. At 4×, maxima were 105.8 ms and 112.0 ms. The local host sent the main JavaScript with compression. Browser process caches and peer host load were shared. Neither loopback transfer nor simulated CPU slowdown estimates a public network or mobile device. The result is for the built-in wall. See [the 2.35 MB real IFC model run](ifc-infra-r205-performance-report.md) for a separate larger source.

Benchmark `ifc-cold-start-benchmark.mjs`, exact run `20261229T162120877Z-89571-9dfb4z`.
