# FEM Export Latency and 3D Focus Rows (2026-12-10)

## 1. Export 22-23 s (harness, not app)
- Instrumented `performVerb` in a headless run: `verbSurface` (finding the action) took 23 s, the click on Execute to the download event about 0.3-0.6 s. The archive is tiny (1.3-6 KB); the app exports well under 1 s.
- Cause: `exportArchive` started its clock before `runAction`, so the effect time included action discovery: `openPalette` waited a full 4 s for a palette entry that does not exist (Export Document lives in the Command panel), then `commandRow` waited 1.5 s per Command category until finding Transfer (about 12 categories).
- Fixes (`matrix-v3/lib.mjs`, `matrix-v3/checks-core.mjs`):
  - `performVerb` records `execAt` immediately before the Execute click; `io.export` measures download latency from it.
  - `openPalette` stops waiting once the palette has rendered (any known entry), instead of waiting 4 s for the missing probe.
  - `commandRow` stops waiting on a category once its row list is non-empty and stable (100 ms polls) instead of 1.5 s fixed.
- Result: 2d `io.export` PASS (verb discovery 25 s down to about 6.4 s, measured effect under budget), 3d `io.export` PASS, 2d `io.import-probe-json`, `io.import-archive` PASS.
- Test: `matrix-v3/export-latency.test.mjs` (config `export-vitest.config.mjs`), 2 tests (2d, 3d) PASS: a slow action discovery before the click does not count toward the export latency.

## 2. 3D focus rows
- App is NOT broken: `focusEntity` re-aims the orbit target; screenshots show the entity at the view centre after Focus (about 24 px off, tolerance 96 px).
- Why SKIP: the 3D selection highlight of a node/support is about 9 px or fully hidden behind the support cone, so the selected-vs-cleared pixel diff was empty after Focus. Also, with the Transform gumball armed the palette's Clear Selection is disabled.
- Fix (3D only, `checks-core.mjs` `focusCheck`/`entityPoint`, `lib.mjs` `diffShots(maxY)`): arm the Transform utility; the gumball is drawn at the selection pivot (the point `focusEntity` aims at). Entity position = centroid of the diff between gumball on and gumball off (the options strip at the clip bottom is excluded). If the entity is off-screen after the zoom displacement, the wheel is backed out once and measured again.
- Results (3D, v3 matrix, h1210 wasm): focus.entity PASS (234 px to 24 px), focus.element PASS (141 to 23), focus.support PASS (224 to 24), focus.load PASS (73 to 23), focus.solid PASS (250 to 25, after the back-off retry). 2d focus.entity still PASS.

## 3. 3D Lasso and Pan
- The 3D editor has no Lasso Select and no Pan utility (3D inventory lists neither; Utilities offers Transform only, marquee is a Shift+drag host gesture, covered by `sel.marquee`; camera pan is covered by the `cam.pan-*` rows). Both rows are now N/A by design (`skipIf: d !== 2`, reason in the docstrings). Not a parity gap to fix unless the product wants lasso/pan in 3D; report: per current inventory it does not.

## Changed files
- `matrix-v3/lib.mjs`, `matrix-v3/checks-core.mjs`, `matrix-v3/export-latency.test.mjs`, `matrix-v3/export-vitest.config.mjs`.

READY (TS live)
