# Meshopt preview path

`🌐️World3dHost/🧩️glb-surface/🟦️.tsx` creates an unconfigured `GLTFLoader` for HTTP through `parseWorldGlb`, while `WorldGlbLoader` calls inherited `super.load` for non-HTTP sources, including retained byte-file object URLs. Three’s installed `examples/jsm/libs/meshopt_decoder.module.js` exports `MeshoptDecoder` (~24.8 KiB source) without another package. The installed GLTFLoader explicitly rejects required `EXT_meshopt_compression` when `setMeshoptDecoder` has not been called and assumes fallback data when optional. Both transport routes need the same configured loader; patching only HTTP parsing leaves local/replicated assets unsupported. The decoder should pass through the repository’s `@semio-tech/ui-react` adapter rather than leak a third-party type.

A dynamic import at first compressed asset could be placed inside an existing asynchronous owned HTTP parse operation, but the inherited non-HTTP loader must also be configured, and the static service worker does not precache Vite assets. First-use offline cannot be guaranteed by such a split without an owned ready-time preload or precache. Static inclusion in the existing renderer asset preserves current in-session availability, at the cost of initial transfer; actual bundler output needs measurement.

The ticket harness `🧪️world-mesh-loading.ts` bundles a browser fixture and runs Chromium with real R3F, but its current fixture uses synthetic loaders. Extend with the actual production World GLB loader seam and a valid independently encoded meshopt triangle fixture, check decoded position/index values and a rendered mesh, and exercise both public HTTP and replicated/object-URL routes, optional fallback, required decoder refusal, cancellation and scoped retry. Run the existing mounted route without the full shell. No source was changed and no browser or heavy build run.


## Implementation and verification

The ui-react Three adapter now exposes a loader configuration function backed by Three’s statically imported bundled Meshopt decoder. The World3D HTTP owned-parse loader and the inherited non-HTTP loader both use it. The decoder is included in the existing GLB surface dependency graph; no separate first-use decoder fetch or new package was introduced.

The language-neutral triangle vector `🔣️meshopt-preview.json` is encoded at test time by the independently supplied `meshoptimizer` encoder into a required-extension GLB. The actual `WorldGlbLoader` consumes that GLB through an HTTP server and a Blob object URL, producing a real Three mesh with the expected positions and indices. The baseline run `20261230T010747133Z-30953-nedo1l` refused the required extension; the fixed run `20261230T010915131Z-36644-7bvoj9` passed both routes. The Bun environment needs a ProgressEvent shim for Three’s object-URL transfer.

This is not a mounted Chromium or rendered canvas proof. A separate direct Bun browser bundle attempt `20261230T010847062Z-34677-a2968h` was blocked because the broad source graph also reaches a replication test module importing `node:url`; no shipped path was replaced to work around that. The existing release Vite build and a freshly mounted browser remain the appropriate end-to-end gates.


## Export continuation

The neutral triangle now also declares the standard omitted Meshopt fallback buffer. Both preview branches still load it (run `20261230T011106448Z-44946-iaqiar`); a separate export assertion is deliberately red on current source, failing before the unposed shortcut with `mesh-parts.missing-buffer` (run `20261230T011037377Z-42809-ctbija`). After that boundary, non-glTF surface access explicitly rejects compressed views. Posed/merged glTF requires valid rebasing of both compressed bytes and fallback buffer identity; simply returning the original GLB or manufacturing an unverified buffer does not satisfy those paths.

The bundled decoder exposes whole-view decoding and an asynchronous worker mode shared globally by all users of that decoder. Without workers its asynchronous method performs the entire WASM decode on the main thread; the shared worker API has no request cancellation or per-operation disposal. A complete change needs an owned bounded decode operation with validated counts, stride, mode, filter, compressed extents and total decoded bytes, prompt cancellation with resource retirement, and normalization/rebasing for every output format. No export production source has been changed while that ownership seam is unresolved.


## Export implementation

The single unposed GLB path now runs canonical model checks and container framing before returning the original bytes. It accepts validated required Meshopt fallback placeholders and retains the old explicit buffer reads for other sources. Cancellation is checked between validation steps and before delivery.

For posed GLB/glTF and surface formats, the model checks each compressed view, then preflights a 64 MiB total decoded extent across every source before creating a dedicated export worker. The worker uses the existing bundled Three decoder through the UI adapter. Each compressed source and decoded result crosses by transferable buffer; one view at a time is normalized to an ordinary buffer. Abort rejects the pending operation and terminates that export’s worker in its `finally` path; malformed streams refuse the named part. The original source bytes are not mutated.

Run `20261230T011749241Z-69651-ar82ol` passed six focused actual-source tests. The neutral triangle is encoded independently with the `meshoptimizer` encoder, with separate compressed vertex and index views. Three’s GLTFLoader and OBJLoader check the posed triangle after GLB, glTF and OBJ export. Tests also cover exact unposed GLB bytes, invalid data, a per-view and a combined decoded extent over the cap before worker creation, and cancellation with one worker termination and no completion. Previous non-Meshopt export suite passed 24/24 in `20261230T011724633Z-68233-53o18n`.

The worker was executed under Bun’s actual Worker implementation, not a mounted Vite/Chromium build. The fresh production Vite worker bundle, browser execution and offline worker-asset availability remain release checks.

## Browser worker and release scenario

The export writer keeps a single unposed GLB byte-identical after container and source validation. Posed GLB, glTF and OBJ normalize compressed views in a dedicated per-export worker, with a 64 MiB total decoded bound and immediate worker termination on cancellation. The current-source Meshopt suite reran after packaging changes, 6/6 in `20261230T012414001Z-93442-p0l5os`; the previous uncompressed mesh-parts suite passed 24/24 in `20261230T011724633Z-68233-53o18n`.

The first real Vite worker build decoded exact fixture positions after URL decoding in the loopback harness, but the worker alone was 1,742,544 bytes and also emitted PDF and CSS assets (`20261230T012141950Z-83846-d4o30b`). The worker now imports the narrow adapter subpath. The same Chrome probe passed with a 22,408-byte decoder worker and a 1,314-byte harness entry only, with a 128 KiB bundle gate (`20261230T012213779Z-86133-w32hbn`).

The standalone production-format Vite harness also ran the actual export writer in Chrome with the real worker. Three independently parsed the three exported formats and recovered the exact translated geometry. Cancellation immediately after the first real post terminated one worker and did not publish completion (`20261230T012452959Z-95921-3ogoa8`). The harness uses the production test-boundary plugin but no full Shell or WASI app. The strict Pages scenario now imports the compressed glTF and checks actual GLB, glTF and OBJ downloads from both mounted Block variants before checking missing-companion refusal. That mounted check awaits a fresh candidate.
