# Viewer Journey Rows Fix, 2026-11-30

Both failures are journey-side. The product (Viewer mode, camera) behaves correctly; no rebuild is needed.

## viewer-camera-wheel-zoom-in-out
- Probe (`viewer-zoom-probe-30.mjs`): baseline orange extent 296x911 (left 360, top 12), 87075 px. After one wheel step it is stable at 340x953 (left 316), 105057 px; zoom-out gives 292x907. Zoom, stability and zoom-out all work.
- Predicate `hasZoomed` (`viewer-paint-26.mjs`) demanded +5% in both axes. Height went 911 -> 953 (+4.6%) because the emblem already fills the canvas vertically and the viewport clips it (bottom 964). The measurement saturates; width (+14.9%) and area (+20.6%) prove the zoom.
- Fix: an axis counts as grown at +5%, or when the extent is larger and encloses the earlier extent (viewport-clipped). Area +8% and equal bitmap size unchanged. Journey also records `evidence.before`.
- Verified live (en, de): row passes.

## viewer-readonly-refuses-edits
- The row clicked canvas position (60,60). Over the canvas the pane chrome overlay (`framework.window.drawingViewCanvas.engagement.toggle`, the "Actions" header at top-left) intercepts pointer events, so Playwright's click never got a hit target and timed out.
- Fix: click the canvas centre with `page.mouse.click`, same as the pointer-inertness row.
- Verified live (en, de): row passes.

## Notes
- Earlier attempts without `repo capacity run` crashed Chromium at boot under memory pressure; run journeys through `repo capacity run --memory=1500 --cpu=1`.
- Row `viewer-example-switch-reaches-viewer` and export/import rows failures in the original run (blank example 1 layer, PNG downloads) are not part of this task.

## Changed files (in T)
- journey-io-viewer-28.mjs (readonly click target, evidence.before)
- viewer-paint-26.mjs (hasZoomed clipping-aware)
- viewer-zoom-probe-30.mjs (new probe)
