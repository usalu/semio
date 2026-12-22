# 🚚️ Asset transport and pointer work (2026-12-22)

`R` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`,
`P2H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost`,
`SP` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

## Confirmed in source
- `assets_json_from_document` PNG- and base64-encoded every asset on every scene projection.
- `P2H/🟦️.tsx` `syncAll` decoded and uploaded every asset whenever the string changed.
- `uploadRasterImageKey` decoded synchronously inside the call; no installed image was ever released.

## Changed
- `R/🚪️io/🎞️scene-projection/🦀️.rs`: manifest entry is `{digest, mime, width, height, data}`; `digest` is the content-addressed child id. Each digest is encoded once, memo dropped when no snapshot owns the image.
- `SP/📥️image-upload/🦀️.rs`: one decode can serve several keys; new `holds_image_key`, `share_image_key`, `release_image_key`.
- `SP/🌐️wasm-session/🦀️.rs`: uploads are queued and decoded in at most 8 ms per frame; new `shareRasterImageKey`, `releaseRasterImageKey`, `holdsRasterImageKey`; `renderProgressJson` reports uploads; `cancelRender` also cancels uploads. The 8 ms share is a chosen budget, not a measurement.
- `P2H/🖼️images/🟦️.ts` (new): `Paint2dImageLedger` uploads only unheld digests, shares equal ones, releases unnamed keys; reset for each new session (reload, second window, reconnect).
- `P2H/🟦️.tsx`: uses the ledger. Pan, pinch and wheel stay local; `setCamera` is dispatched at gesture end, and for a wheel burst at most once per frame. Scene cameras are ignored while a local camera is uncommitted. Repaints go through the frame scheduler.
- `P2H/✍️editing/🟦️.tsx`: canvases are resized only when size or pixel ratio changes; brush and eraser draw only new segments on a second canvas; drawing is once per frame. Points, stream batches and commits are unchanged. `onCameraChange(camera, ended)`.
- `🪪️WasmSessionLoader/🟦️.tsx`: three new session methods.
- Tests: shared fixture `SP/🧪️tests/🧫️fixtures/🚚️asset-transport/🔣️.json`; new `R/🚪️io/🎞️scene-projection/🧪️tests/🔬️unit/🦀️.rs` (encode counts), one test in `SP/🧪️tests/🔬️unit/🦀️.rs` (`image` pixels), `P2H/🧪️tests/🚚️asset-transport/🟦️.ts` (upload/decode counts, `sharp` pixels; registered in the React vitest config); one test each in the overlay and navigator-camera suites; session mocks and fixture extended.

## Not done
- "Sent only for digests the canvas does not hold" is **not** met on the guest-to-browser lane: the manifest still carries every image's base64 whenever the assets lane is sent. Only encode, upload and decode are skipped. The fix is to publish `data` through the on-request scene content (`SceneContent` / `prepare_scene_pages_with_content` in `🔌️plugin/🪟️window`) that another worker is building; its `🧊️content/🟦️.ts` is not on disk yet, and wiring it needs raster's windows and the Interpreter paint-2d lane.
- The native wgpu host (`⚙️EngineCanvas … paint-editor-and-composite`) still re-uploads every image on change. It reads `data` only, so the new fields do not break it.
- A decode that fails after queuing is shown as the progress error and is not retried until that image changes.
- The pixel-selection mask overlay build (audit item 10, other part) is unchanged.

## Acceptance scripts
`data-assets-json` keeps its shape (`{key: {mime, bytes, width, height}}`), so `🔬️raster-browser-workflow.ts` needs no change. The first canvas in the surface is still the WASM canvas.

## Tests run
- Vitest, as on disk: 78 passed; the navigator-camera and timeline suites do not load because `🗣️Interpreter/🚚️surface-scene-lanes/🧊️content/🟦️.ts` and `🌐️World3dHost/📐️working-plane/🟦️.ts` are missing (not mine).
- Vitest with those two modules stubbed by a config outside the repo: 100 passed, 1 failed: `publishes viewport dimensions once per size and recipient` expects `onAction` without its second (`lifecycle`) argument, which `dispatch` already passed before this change.
- Bun: `✍️editing/🧪️tests/🟦️.ts` 87 passed, paint-witness 7 passed.

## Untested
- All Rust (not compiled), the wasm bindings, any real browser, GPU or pointer behaviour. No speed was measured.
