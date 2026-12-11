# Draw Browser Baseline

The English editor journey ran on the local held prototype publication `f7a274011397bf058a1a6481` with component `20396f44b7c913e159b2bab07ae6034d8084dddf3eccd730f3e0433da4845b1a`. The host served this earlier publication in diagnostic mode. The test used Chromium 156.0.8078.4 with SwiftShader and a 1600 × 1000 viewport on macOS arm64. The component receipt matched at the start, and an independent post-journey read matched all three served Wasm core extents and hashes. [Core identities](diagnostic-draw-cores.json)

| Observed editor operation | Elapsed |
|---|---:|
| Navigation to ready | 15.216 s |
| Navigation to painted Demo | 17.340 s |
| Demo to Blank Drawing | 3.175 s |
| Blank Drawing to Demo | 1.715 s |
| Paste | 1.362 s |
| Cut | 0.345 s |
| Rectangle pointer-up to committed layer | 1.294 s |
| Commit observation to changed canvas capture | 1.028 s |
| Undo | 0.475 s |
| Redo | 0.488 s |
| Edited PDF export and verification | 5.065 s |
| Reload to restored layers | 12.825 s |

These are one-run elapsed observations under the browser harness, including its polling where applicable. The canvas checkpoint includes screenshot capture. The folder event log grew by 8,985 bytes through the edit and history operations. PDF.js independently rendered the 200 × 200 artboard. The rectangle changed 289 pixels. The saved and reopened PDF raster digests matched exactly.

Blank Drawing had 175 measured guest crossings totaling 2.531 s and a 568 ms maximum. Demo had 74 crossings totaling 1.308 s and a 469 ms maximum. The observer also captured the worker's expected drive capacity. The worker emits actual drive poll counts separately, so the recorded expected counts cannot be compared to historical actual-step measurements.

The SVG chooser accepted the 48-shape workload. A screenshot showed the mixed shapes painted on the artboard and editable rectangle, ellipse, and path rows under the imported SVG group. The browser test timed out because it expected 48 top-level layers. Draw correctly reported one root layer. The Artifact tree virtualizes child rows and reports the full logical child count on its window. The next verification must assert that logical count and independently verify the exported SVG geometry at all three scales.

This run establishes a baseline for the earlier prototype. The fresh source publication and optimized build still need matching measurements.
