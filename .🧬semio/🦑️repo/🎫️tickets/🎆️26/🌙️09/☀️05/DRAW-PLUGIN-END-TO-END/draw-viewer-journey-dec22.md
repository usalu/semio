# Draw Viewer journey, 2026-12-22

Server: http://127.0.0.1:52497/ (source cut 94b52c890c65, prototype). Script: viewer-journey-26.mjs, run directly via `repo tools exec --light node`.

Pin: component sha256 0216d3ab83b6d3c5cadb2579244d54e3ed45936c6f0dcb8e6e970de2f003cb60, taken from the served `receipt.json` (wasmSha256).
Cores: core.wasm (177329816 B), core2.wasm (1187 B), core3.wasm (531 B). The names came from the wasm responses seen in a probe load. Identities are sha256 and bytes of the served bytes, saved in 🗑️generated/viewer-cores-dec22.json.

The attestation wrapper could not run. `draw-browser-paths.ts` is absent from the ticket folder, so the source-cut component pin was not checked against the published model head or `verify-published-draw-receipt.ts`. The pin was checked only against the served receipt, and the cores only against the served bytes.

## Results
- en: passed. Steps: initial-editor, viewer-visible, viewer-read-only, viewer-wheel-zoom, editor-restored. 0 errors. All 3 cores served 200, not via service worker, hash and size matched.
- de: passed. Same 5 steps, 0 errors, same cores.

Reports: 🗑️generated/vj22-en/report.json and 🗑️generated/vj22-de/report.json.

## Fix
None in product code. The identities passed to the script must carry `url` as well as name, bytes and sha256 (script line 60). My first invocation omitted it and crashed in the response handler. That was an input error, not a product bug.
