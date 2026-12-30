# Decoder production fixture

`decoder-production.html` imports three Draco and two Basis assets with Vite `?url&no-inline`. `decoder-production.cjs` builds them with a nested base, serves the output with Vite preview, and checks the HTML and five asset HTTP responses in headless Chromium. Output is confined to `🗑️generated/decoder-production`.

The isolated production run passed through `repo tools exec --light node`: HTML returned 200, as did each asset:

- `/nested/assets/draco_wasm_wrapper-DxJM36Ib.js`
- `/nested/assets/draco_decoder-C32yEggz.wasm`
- `/nested/assets/draco_decoder-fzg4nYZr.js`
- `/nested/assets/basis_transcoder-o4Hde_L7.js`
- `/nested/assets/basis_transcoder-VXdx5NbI.wasm`

## Packed and versioned Chromium proof, 27 December

The full static pack and versioning path kept the Draco wrapper bytes identical to the Vite artifact and retained valid routes for all three decoder assets. Chromium decoded an exact three-vertex fixture twice, rejected a deliberately corrupted payload, and closed all three privately owned workers. All 36 adjacent static packaging tests passed. The focused loader suite passed all 17 tests, including pausing after response headers and releasing the response reader.

## 13:06 UTC current browser linkage

A shared source update had removed the preview loader export. The adapter now has its own provider module, with a renderer-scoped loader class and private parse-time decoder lifetimes. TypeScript strict diagnostics and all 2,368 current browser-entry modules passed. The native Vite and packed/versioned Draco tests decoded the exact triangle, rejected corruption, and terminated every worker. The live Vite test also held a decoder download open while a sibling buffer failed and observed all four workers retire. Meshopt loaded once for the compressed fixture and stayed unloaded for the plain fixture. Chromium decoded an 8 × 8 KTX2 texture and retired its one worker.
