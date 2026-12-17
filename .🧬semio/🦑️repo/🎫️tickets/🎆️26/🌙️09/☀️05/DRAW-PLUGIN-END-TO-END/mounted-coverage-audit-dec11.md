# Mounted Draw Coverage Audit

The English `draw-end-to-end` plan in `run-fresh-draw-browser.ts` covers large PNG and JPEG ingestion, layer scrolling, vector workloads, repeated and persisted SVG intake, group and appearance persistence, raster viewing, 192/768-shape edits, startup, viewer behavior, and PNG/PDF/SVG/DXF/DWG/TXT/JSON/archive interchange including archive roundtrip and SVG import. These are planned cases, not proof of a successful run.

The highest remaining coverage gap is direct editing across the exposed Draw command and tool surface in the held source. The same served artifact can be exercised by these existing browser journeys, which are not included in the mounted plan:

- `journey-tools-keyboard-28.mjs` covers pen and polygon commit/cancellation, marquee/lasso/direct selection, node movement and deletion, path simplification, gradient editing, raster tracing, rapid keyboard nudges and history. The held Draw source exposes canvas gesture, `edit-path`, `edit-fill`, and selection commands. The journey accepts `en` and a served URL; it also instruments a served program-dispatch module, so its result includes that instrumentation.
- `journey-layers-arrange-28.mjs` covers selection modes, inspector visibility/locking and style/transform edits, ordering and layer drag/drop, align/distribute, all four boolean operations, clipboard and history. Held source exposes `edit-selection`, `combine-boolean`, layer and related commands. It accepts a served URL and explicit locale; check its current invocation header before running.

Run the journeys against the same receipt-verified host via the repository tool ingress and preserve the wrapper's before/after artifact verification. The scripts are not presently wired into that wrapper; no result for the held artifact is established by this audit. No builds or journeys were run.
