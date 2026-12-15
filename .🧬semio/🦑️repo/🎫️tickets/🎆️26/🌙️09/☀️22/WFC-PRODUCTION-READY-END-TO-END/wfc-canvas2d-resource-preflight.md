# React and WGPU Canvas 2D resource preflight

The registered in-source test owner is `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx`; it imports `🧪️tests/🚚️surface-scene-lanes/🟦️.tsx` through `registerTests1` under Vitest. The ticket-local `wfc-react-scene-vitest.config.ts` runs the real module in jsdom with one worker and no browser or native compilation. From repository root:

```text
repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-react-scene-vitest.config.ts -t 'canvas-2d paged scene carrier|authenticates addressed scene segments' --maxWorkers=1
```

Result: one test file passed, four tests passed, 240 skipped, in 2.78 s. The three Canvas 2D cases cover declared lanes, matching layers/source texts, and oversized layer restoration. The separate addressed-resource integrity and page reassembly case uses the World3D lane, not Canvas2D. Consequently the requested specifically addressed Canvas2D case is not present in the current registered test source; these four passes do not establish that combined case or a mounted Bitmap render.

WGPU source explicitly recognizes `Canvas2dSceneLane` keys and selects a Canvas2D typed surface/manifest in `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/🦀️.rs`, requests resource pages through its candidate window/generation and transfers verified Canvas2D lanes via `handoff_verified_canvas2d_lane_digest`. The latter handles Layers, ToolRunTrace and RasterSources, while rejecting OverlayLayers as an addressed lane. The renderer's `🗣️Interpreter/🎯️targets/🧊️wgpu/📄️retained-document-consumer/🦀️.rs` probes the candidate scene resource and asks `ui_image_loading::publish_window_resource_page` for each owner/page. Existing resource tests check kind ownership and cross-kind refusal; a Canvas2D retained-tree handoff fixture also exists. This supports the same producer format at the source boundary, not a proven WGPU Bitmap end-to-end pass: the actual R10 component and native WGPU mounted page reader were not run.

## Addressed Canvas2D case

The registered Interpreter suite now includes `resolves addressed canvas layers through all pages into the scene`. It constructs a real Canvas2D Layers body, a 131,096-byte JSON payload, authentic owner and digest markers, rejects a different window, receives both resource pages in order, and checks the exact resolved scene JSON. The one-worker jsdom command above with `-t 'resolves addressed canvas layers'` passed one test (244 skipped) in 2.62 seconds. This is a focused receiver/projection test, not a mounted WGPU or Bitmap browser run.
