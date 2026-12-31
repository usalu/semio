# Draw image viewport bounds

Zoom to Fit and viewport image loading now use the same world bounds for rotated pictures and affine-transformed assets. The bounds cover the painted rectangle when image dimensions come from the layer or paint defaults. Viewport filtering also honors stored originals with bounds and no explicit image kind. The shared calculation removes the per-picture corner arrays previously used for viewport checks.

The new regressions cover a quarter-turn, a negative turn with a negative dimension, and an affine picture with omitted dimensions. Three.js independently calculates the corner bounds. All three checks reproduced the fit bug before the implementation in run `20261230T155139982Z-72933-r8v6u5`.

The complete Canvas2d suite passed 62 tests and 326 assertions in run `20261230T155244028Z-89366-vlbl85`. The mounted startup, image loading, and original retention suites passed 13 tests in run `20261230T155244029Z-89364-o0ntt9`. An earlier mounted run caught stored originals without an image kind, and the shared bounds check now recognizes those records.

At 15:52 UTC the host still held both production producer jobs pending recovery. The staging run is waiting for their receipts, and Chromium and WebKit verification and Pages promotion remain queued. The Pages manifest still identifies the existing build as a preview.
