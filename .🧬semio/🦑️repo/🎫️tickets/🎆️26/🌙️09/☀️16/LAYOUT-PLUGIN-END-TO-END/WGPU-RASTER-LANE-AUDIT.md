# WGPU Raster Lane Audit

The WGPU Canvas2d renderer parses the raster source lane as an array of string pairs and clears it on a duplicate, matching the browser handling of malformed or duplicate pairs. A scene node resolves its asset ID through that map before queueing its data URL.

The queue helper in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs` strips only PNG and JPEG data URL headers. GIF and WebP data URLs pass the rendering prefix check but fail base64 decoding because their headers are retained. The framework scene raster ownership fixture claims native GIF and WebP decode, but the current encoded image decoder in `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs` accepts only PNG and JPEG. Consequently, removing those headers alone cannot make GIF or WebP paint. Layout accepts both formats; its document-original path normalizes to PNG before queueing, while a GIF or WebP raster lane or inline proxy remains affected.

The existing icon codec has a private data URL parser recognizing PNG, JPEG, JPG, GIF, and WebP; it does not provide a reusable public parser or a GIF/WebP pixel decoder. A complete fix requires shared MIME admission and actual bounded GIF/WebP decoding or an equivalent supported rasterization route, with a language-neutral fixture and an independent decode oracle. The format-decoding gap remains unresolved.

## Format Boundary

The raster ownership fixture describes reference-underlay and mesh-paint paths; it separately claims native GIF and WebP decoding and limits full-quality acceptance to PNG and JPEG. The native reference-image path in `♾️infinite/🌍️world/🧱️scene/🥽️brush-lod-and-style/🦀️.rs` delegates to the same PNG/JPEG-only framework pixel decoder, so that native capability claim overstates current behavior. Browser originals use the bounded bitmap-to-PNG route in `🎞️frame-worker/🖼️canvas-original-decode/🟦️.ts`, which is not a native cross-platform decoder. A complete no-dependency solution needs bounded cancellable in-house GIF and WebP codecs under the pixel image abstraction, explicit per-route capability declarations, and shared corpus tests compared with an independent decoder.

## Upright Proxy Paint Order

Layout projects an upright image proxy as a Canvas2d `kind:image` record. Its WGPU path emitted a raster quad after preceding vector paint without opening the required next draw layer. Added the existing `order.quad` transition immediately before emission.

Changed files:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-raster-order/🔣️.json`
- `wgpu-raster-order-oracle.cjs` in this ticket.

The independent `@napi-rs/canvas` compositor oracle passed: the first sample is opaque blue and the later vector sample is opaque green; reversing the first two records produces different pixels. Run from repository root with `repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/wgpu-raster-order-oracle.cjs`. Native test is pending serial availability: `repo test-rust -- semio_renderer_wgpu_scene_ink_tests::canvas2d_tests::upright_proxy_follows_vector_paint_order`. The file-based dry-run could not discover the nested path module; the package root explicitly includes it.

## Picker to Paint Trace

Layout advertises PNG, JPEG, GIF, and WebP in `📂️image-picker/🦀️.rs`. The reserved import job scans signatures and dimensions, commits original bytes, and creates a link with `proxy_data_url: None` in `🎞️reserved-import-job/📎️committed-image.rs`. The projected frame therefore uses the document-original selector. Raw GIF/WebP raster-lane decoding is not required for this picker-created path, though independent authored proxies and scene assets can still carry such sources.

For native WGPU the shell original cache admits at most 1 MiB. It directly forwards PNG when its width times height is at most 262144 and JPEG by signature. GIF, WebP and larger PNG enter `decode_canvas_browser`, whose native implementation always fails, leaving the placeholder. Browser WGPU admits up to 4 MiB and routes those formats through the bounded browser bitmap-to-PNG helper (maximum decoded result 262144 pixels and 1 MiB); its static image metadata gate rejects animated PNG/GIF/WebP and dimensions over 2048. A decoder failure or credit denial leaves the placeholder.

The React `readCanvasOriginal` port validates the owner and hash, reads at most 1 MiB, and uses the same static metadata gate. At the observed live snapshot, however, `📐️Canvas2dHost/🗂️layers-session/🟦️.ts` has no constructor port parameter, no production reference to `readCanvasOriginal` and no `documentOriginal` paint branch; the existing `🧪️tests/🖼️original-cap` expects those. This is a separate missing handoff pending reconciliation with concurrent changes. Ordinary proxy and raster lane sources instead use browser `Image.decode`.

The actual native original normalization path has no platform-neutral GIF/WebP codec to reuse: both the original and reference-image native consumers eventually need bounded decode, whereas browser normalization relies on browser APIs. Completing advertised native formats requires in-house codec support behind the shared pixel decoder or a cross-platform system codec interface; the latter must be implemented for each target without adding a runtime library dependency. PNG over the current 262144-pixel threshold can instead reuse the existing PNG decoder and bounded resize/encode owner, if wired as a retained, cancellable path and validated against its resource limits.

## React Original Test Ownership

The React `🖼️original-cap` suite now uses the real `readCanvasOriginal` reader and Canvas2d session with the shared independent PNG fixture. It checks four active requests and fifth admission, actual painting, stale page retirement, refusal retry on scene sync, and URL release. The React renderer test config now includes the suite in its long element corpus. A light TypeScript syntax and fixture-path check passed. The focused real-port Bun smoke in `react-original-smoke.ts` passed with stale receipt and teardown; run it with `SEMIO_LANGUAGE=en repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/react-original-smoke.ts`. Full managed Vitest remains pending the serial lane: `SEMIO_TEST_LEVEL=long repo test-file -- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖼️original-cap/🟦️.ts`.

## React Viewport Interest

The Canvas2d original owner now uses the rotated rectangle painted by the original-image branch and the signed camera viewport to select interest. It keeps unknown geometry and unknown transforms eligible, and retains a selector if any associated image intersects. Existing cancellation and URL retirement handle images that leave the viewport; reentry opens a fresh request. This reduces offscreen work but is not an aggregate decoded-byte budget.

The language-neutral corpus is `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-original-viewport/🔣️.json`, also consumed by the owned React original-cap suite. The real-owner `react-original-smoke.ts` failed on an offscreen case before the change and passed afterward, including pan reentry, in-flight retirement and shared selectors. The independent Canvas pixel oracle passed via `SEMIO_LANGUAGE=en repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/viewport-oracle.cjs`. Light TypeScript syntax and fixture resolution passed; the managed React suite remains pending the serial lane.

## Viewport Hot Path

Original reconciliation now computes validated world viewport bounds lazily once per pass and performs scalar per-record geometry checks. Frames without an eligible original or current port avoid the temporary interest map; ownership retirement still runs. Zoom-zero fallback, signed zoom, unknown geometry and transform handling are unchanged. The real-owner Bun smoke and independent Canvas pixel oracle both passed again, including moved-camera eviction, reentry and stale reads. No native or managed heavy tests were run.

## React Original Bitmap Ownership

The React Canvas2d original owner now uses the existing `decodeReferenceImage` helper when `createImageBitmap` is available. The metadata gate caps each source dimension at 2048, below that helper’s 16-megapixel resize threshold, so this path keeps source resolution. Ready bitmaps are closed on offscreen removal and detach, and stale completions close before publication. Ordinary current decode errors fall back to the existing Image/object-URL path; stale or AbortError results do not. Current AbortError is marked refused until scene sync to prevent a repaint retry loop.

The actual-owner Bun smoke passed bitmap success, no source URL on bitmap path, offscreen and detach close, ordinary fallback, abort refusal, and stale completion close, along with existing viewport and receipt tests. The owned React original-cap suite contains corresponding cases. Light TypeScript syntax and independent viewport pixel oracle passed. Managed Vitest and full typecheck remain pending the serial lane.
