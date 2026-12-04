# Viewer-Only Browser Smoke

After a current BIM publication is ready, run the ticket `bim-browser-smoke.ts` with `BIM_SMOKE_VIEWER_ONLY=1`, `BIM_SMOKE_EXAMPLE=house` (or `office` or `demo`), `BIM_SMOKE_URL` set to the served shell, and `BIM_SMOKE_COMPONENT_SHA256` set to the exact served receipt `wasmSha256`. Use the usual capacity admission. This goes directly to `?example=<id>&role=viewer`, checks the pressed Viewer role, waits for World and Plan canvases and the exact example-specific indexed World geometry witness, and rejects captured browser/HTTP errors. House additionally requires a positive scene-page progress observation. The receipt is rechecked after rendering. Its success message says `viewer-only`; it does not claim Editor, IFC export or independent IFC validation.

`BIM_SMOKE_VIEWER_ONLY` accepts only `0` or `1`; `1` rejects edit, archive and editor camera flags before browser launch. Without this option the full acceptance remains the default. Failure JSON and optional replay/selection captures use a `viewer-only` suffix to preserve full-run evidence.

Verification: `repo tools exec --light node -- --test <ticket>/bim-smoke-mode.test.mjs` passed both tests; Bun transpilation parsed the smoke, and an incompatible Viewer/edit invocation refused before browser launch. No browser or component build was started.
