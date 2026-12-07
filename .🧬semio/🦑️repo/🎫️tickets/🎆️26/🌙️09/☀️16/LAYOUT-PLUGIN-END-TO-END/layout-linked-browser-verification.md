# Linked asset browser verification

The first HMR-off run used the exact published Layout WASM from `56be01b39975`. Chromium opened the Linked Asset example and rendered the chart proxy in Blueprint and Preview. The export journey reached the SVG command click and timed out after 120 seconds without a download. Its failure screenshot shows the palette closed. The placement journey dragged the catalogue handle towards Blueprint, reopened the Artifact panel and timed out after 45 seconds with the original frame count. These first reports did not preserve the page console.

The driver now saves bounded console evidence and writes checkpoints for the painted linked frame, the physical drag hit targets, a newly placed frame, and the SVG command submission. It verifies the pointer starts on the transfer handle and lands on the addressed Blueprint surface. If the command opens an execution form, the driver submits its visible Execute control. It still requires a genuine SVG download and independently verifies its embedded raster data, including two matching images after placement.

Diagnostic retry `20261206T112914648Z-71861-yd2mob` is queued behind the current browser plans. The prior failures establish incomplete browser behavior. The revised driver has passed syntax parsing. The next live run must locate the actual failure boundary.

The native painted archive test finished source admission for 981 units and moved to per-unit lookup. Repo reported that the fleet closure lookup was unavailable and continued via its normal fallback.
