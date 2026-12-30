# 3D native acceptance readiness

The current focused browser journey is `poc-3d-smoke.mjs`. It opens the supplied static site, selects Mesh Workbench, requires seven evaluated nodes and visible solid mesh data, then selects Box Fillet Preview and checks the authored geometry extents change from 2 to 2.1 when the size slider is edited. It collects console, failed request and HTTP errors and writes screenshots and timings only after success. The box bounds use the authored workflow fixture; visible scene data does not independently establish GPU pixels were painted.

The previous source audit `browser-3d-edit-audit.md` explicitly leaves the staged DOM, selector uniqueness, slider step and actual scene JSON unverified. `poc-native-acceptance.md` calls for the full selected component roster and trial verification before running the browser. The historical notes refer to cut A and channel 28, so they cannot establish correctness of the current channel 27 Pages artifact. No newer successful 3D trial evidence or concrete reproducible source failure was identified in the reviewed notes. No browser, build, source or artifact was changed in this review.

On a failure, retain the exact failing locator and the harness's runtime errors and completed loopback summary; distinguish release artifact mismatch, example selection and evaluation failure from source defects before changing code.
