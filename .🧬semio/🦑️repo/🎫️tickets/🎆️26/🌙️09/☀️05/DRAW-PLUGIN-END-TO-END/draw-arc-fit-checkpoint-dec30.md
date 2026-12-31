# Draw canvas fit includes arc extrema

Zoom to Fit, Zoom to Selection and the navigator previously bounded an SVG arc by its endpoints. A semicircle could appear to have no height. The renderer now checks extrema inside the signed angular sweep after applying the layer affine transform. The same endpoint-to-ellipse conversion is shared with the existing funded path flattener, including SVG radius correction.

Both neutral arc cases reproduced the underfit in `20261230T154558467Z-89399-7m7eaw`. The two cases and five existing bounds cases passed in `20261230T154639190Z-98940-mjagsk`. Three.js independently sampled each arc, including reflected coordinates. The full Canvas2d suite passed 56 tests in `20261230T154656938Z-3851-emoioo`; eight funded flattening tests passed in `20261230T154656848Z-3853-5srrhs`, including independent Sharp coverage for ellipse flags. Both release provenance cases passed.

The managed production pipeline remains live and the build outputs are not yet available for pinned Chromium and WebKit verification. The local Pages checkout still contains the prior preview.
