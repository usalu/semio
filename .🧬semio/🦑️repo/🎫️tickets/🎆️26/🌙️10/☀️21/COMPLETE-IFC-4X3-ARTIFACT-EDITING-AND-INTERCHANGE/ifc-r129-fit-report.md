# R129 fit orientation candidate

The ticket-only [overlay](ifc-r129-fit-overlay.ts) replaces only `fit`: reset zoom and pan to the same initial framing while retaining yaw and pitch. `setDirection` remains unchanged, including explicit orbit reset. Fit button and Home share the existing `fit` closure. The independent language-neutral camera vectors are [here](ifc-r129-fit-cases.json); focused source tests pass 27 assertions in `20261228T112209706Z-73561-vld30g`. The first invocation was rejected before executing because its Bun test path lacked `./`; the corrected invocation passed. No normal source or release inputs were changed.

## Completed-frame behavioral contract

[The frame contract](ifc-r129-fit-frame-contract.json) uses the existing asymmetric wall fixture. Select front, rotate once, fit and capture a nonempty raster only after a behavioral expected-bounds observation; zoom and pan until its raster differs, activate Fit and poll until the canvas raster equals the first fitted custom-orbit raster. Repeat with Home. This exact target raster is a completion witness for these deterministic transitions, not a two-animation-frame delay or merely hidden progress. Retain the selected entity and orbit label. Run front, side and top preset fit regressions, wide and tall, with the same target-raster method. Disable nondeterministic overlays if any. If no reliably distinguishable reference exists, fail rather than claim completion.

The first custom-orbit frame itself needs an independent expected-bounds assertion: project the eight fixture bounding-box corners with Three.js matrix transformations for the known yaw and pitch and compare the nontransparent pixel bounds with the expected enclosing box at raster tolerance. The separate model radius and center must be derived from the entire loaded preview, not assumed from the selected wall; verify the sample geometry and canvas dimensions first. Pixel clipping, antialias and hidden faces require a documented tolerance. For Fit, use the actual fixture and both viewport aspect ratios. An independent executable projection oracle and real browser test remain to be implemented and run before staging; this report is not evidence that the preview encloses the fixture.

The app has asynchronous drawing and queued follow-up frames; `#frame-controls` becoming hidden alone is insufficient to identify the latest frame. The proposed behavioral raster target needs no product instrumentation. The neutral source test proves framing state and preset behavior only, not painted pixels or IFC geometry. Browser, full build and the independent geometric comparison have not run.

## Independent projection check

[Three.js oracle](ifc-r129-fit-projection.test.ts) independently transforms all eight corners of the existing 4 × 0.2 × 3 wall box and matches the actual projection at the proposed oblique orientation in wide and tall frames; all corners lie within the viewport. It passed 96 assertions in `20261228T112323031Z-76556-krm89f`. This uses a fixture-sized synthetic whole-model box and does not establish the loaded sample’s real overall center, radius, or painted pixels; a mounted browser comparison remains required.

## Browser regression prepared

[The focused browser test](ifc-r129-fit-browser.test.ts) uses the sample and polls for the distinct orbit raster and exact fitted target after Fit and Home, then checks the actual opaque-pixel bounds remain within the canvas, selection and fixed presets for wide and tall viewport windows. It uses no test-only product state. The browser has not run, and the painted-bound check is not an independent numeric geometry comparison. A candidate build and isolated gate must be coordinated before publication.

The actual Chromium red exercise on exact R129 was `20261228T112529499Z-81796-zoal36`. The fixture loaded, the custom orbit painted inside the viewport, and pan/zoom changed the raster. The first Fit action never restored the custom-orbit raster (line 47, after six assertions); this is the expected defect. Combined candidate green proof remains pending.

The fixed Chromium interaction passed on exact R130 in the focused core run `20261228T113132431Z-98858-y3x81h`, including 82 assertions for eventual rasters, Fit and Home at two viewport sizes, fixed presets, selection and unclipped painted bounds. The installed source test passed as part of the 7-test run `20261228T113901315Z-53262-nn50ec`. The layout still relies on the original renderer’s normal bounds computation.
