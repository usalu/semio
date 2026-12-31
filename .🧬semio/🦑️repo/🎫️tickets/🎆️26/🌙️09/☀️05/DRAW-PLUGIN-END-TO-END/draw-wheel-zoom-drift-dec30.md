# Wheel zoom round-trip drift

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts:8–9,77–78` uses factors 1.1 and 0.9 for opposing wheel notches. At a fixed anchor away from zoom bounds, each up/down pair leaves zoom at 99% of its starting value; 100 pairs reduce it to approximately 36.6%, with corresponding camera movement. `🗂️layers-session/🟦️.ts:1328–1338` applies this calculation to its wheel intent.

The existing frontend input-contract test checks each factor separately at `🧪️tests/🖱️input-contract/🟦️.tsx:397–403`, so it misses the composed behavior. Add a test applying opposite notches at the same off-center anchor and asserting the original x, y, and zoom within floating-point tolerance; use reciprocal factors and align the Rust camera implementation. This can be verified at the frontend test level without Cargo. The Canvas2dHost local path is established; whether the currently mounted release uses this wheel path still requires verification.


## Implementation and evidence

Draw’s normal editor projects `Canvas2dScene` through `scene_surface(..., SurfaceKind::Canvas2d, ...)`; the renderer registers `canvas-2d` with `Canvas2dHost`, whose scene phase instantiates `JsonLayersCanvasSession` and whose notch path calls `wheelCameraAtScreen`. This is source-route evidence, not a claim about a particular deployed release. Native `camera::wheel_screen` uses the UI styling wheel factors and previously had the same 1.1/0.9 asymmetry.

The shared fixture now specifies 100 opposite-notch pairs, an off-center anchor and 1e-10 tolerance. The real TypeScript function failed red before the change with 86.59995132144982 world units of x drift (run `20261230T191411772Z-19410-6tb2pe`). The wheel-out factor is now `1 / 1.1` in TypeScript and Rust, with pinch, pan and clamp code unchanged. The burst assertion now expects return to the original zoom.

The mounted input wheel filter passed 6/6 (`20261230T191602951Z-29860-xogd0y`); 57/57 other selected input cases passed with the navigator-map keyboard case excluded (`20261230T191658961Z-78334-ejn3oh`). The initial full light run also failed that navigator-map case because the element was absent in this standalone config; that case is outside this wheel change. A separate direct test of the actual camera and third-party gl-matrix anchor oracle passed 2/2 (`20261230T191626608Z-53110-drqcxi`), including both zoom bounds. The native fixture-backed test `semio-framework-canvas-camera::wheel_opposites_restore_the_off_center_camera` is queued under `20261230T191504080Z-70705-s7g9e6`; it has not yet compiled or run.


## Navigator fixture correction and full suite

The navigator failure was caused by the mounted-input WasmCanvas mock: it called `session.setSize` but omitted the real component’s `onResize` callback, so the navigator always saw a zero-sized viewport. The test-local ResizeObserver stub could not affect that mocked canvas. The shared mounted-input seam now reports the same width, height and DPR to `onResize`, and the ineffective navigator-only observer stub was removed. The complete input-contract suite then passed 58/58, including navigator keyboard movement and all wheel cases (run `20261230T191901943Z-16978-oi3saa`).

The other mounted-input seam consumers exposed a kept-view fixture whose only authored shape was incorrectly marked as a transient overlay. Removed that role, retaining the production rule that transient overlays are excluded from fit. The combined input-contract, context-pick and kept-view suites passed 74/74 (run `20261230T192021855Z-133-3g5js7`).
