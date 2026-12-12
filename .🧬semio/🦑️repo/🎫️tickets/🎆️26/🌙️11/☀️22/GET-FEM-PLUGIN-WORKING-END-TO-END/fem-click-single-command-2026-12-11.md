# FEM 2D click costs one guest command (2026-12-11)

## Contract (domain-neutral, declared)
The utility declares its pointer contract in the canvas `meta` layer record, next to `leftDragPans` / `rightDragPans`: new field `releaseAfterMove: boolean` ("the utility completes its work on the press; its release matters only after the pointer travelled past the click threshold"). Absent or false: the release is always sent (marquee, lasso, transform, pan, any other utility).
- Type/schema: `Canvas2dHost/🖍️layer-paint` `CanvasLayerRecord.releaseAfterMove`.
- Declaration: Rust `fem2d_canvas_meta_utility_layer` (canvas-gesture) sets it true for select-direct only.
- Shell: `Canvas2dHost/🗂️layers-session` adopts the field with the meta layer, tracks travel from the press (same 4 px threshold as pan), and on release of an untravelled press calls the new lane method `drop()` (`ShellHost/🎯️input-ledger` `GestureSampleLaneV1.drop`: closes the active gesture, no wire item). A plain click sends `canvasPointerDown` only.
- Cancellation unchanged: pointercancel / lost capture still send `canvasPointerUp { cancelled: true }` for any open gesture, moved or not (the press may have started a gesture the guest tracks).

## Laws
- `Canvas2dHost/🧪️tests/🖱️gesture-sample-lane`: plain click sends only the press and frees the lane; a shift-drag past the threshold sends down, move, up; undeclared utility keeps the release; cancel still ends the gesture (moved and unmoved). 
- `🧪️tests/🎯️input-ledger`: `drop` closes the gesture without a wire item, no-op outside a gesture.
- Rust: `the_meta_layer_declares_that_only_direct_select_needs_no_release_without_a_move` (+ existing meta test): 2 pass (lane C:\t\pp).
- Run: `bunx vitest run --config matrix-v3/click-vitest.config.mjs` (gesture-sample-lane, input-ledger, input-contract): 3 files, 101 of 101 pass.

## The failures found in the same files (not caused by this change)
- 10 camera/wheel failures in `Canvas2dHost/🧪️tests/🖱️input-contract`: older break, not mine and not a peer's in-flight edit. Cause: commit 2dab52f8517 (12-09) raised the React host debounce `CAMERA_SYNC_DEBOUNCE_MS` from 120 to 800 ms on purpose (`fem-camera-latency-2026-12-09.md`, law `camera-paint-count` asserts >= 500), but the tests advanced fake timers by the literal 120 (and the fixture `settleDelayMs: 120`), so the debounced `setCamera` never fired. A single wheel test passed in isolation with a longer advance, which proved the host publishes correctly. Fix: the tests wait `CAMERA_SYNC_DEBOUNCE_MS` (imported from the host's `🟢️shared`), not a copy of the number. The fixture field `settleDelayMs: 120` stays: it is the native wgpu host's schedule (`scene-camera-dispatch` hard-codes `+ 120.0`, the Rust law reads it), a different host with its own delay. The 3D orbit/pan/zoom path is untouched (`World3dHost` uses the same constant, unchanged).
- "stalled batch" 256 vs 300: HEAD half-landed. `pointer-lane` passes `overflow: "newest"` to `createGestureSampleLaneV1` and its law expects a stalled batch to hold the newest 256 samples, but the lane had no such option (it split into a second batch, so `owed()` was 300). Added `overflow?: "split" | "newest"` to the lane ports (default `split` keeps the ledger law "drops nothing"); `newest` drops the oldest sample of a full live batch. New ledger law `overflow newest keeps a stalled batch at maxBatch by dropping its oldest samples`.

## Browser (wasm published 12:05, 6086 answering)
- `node matrix-v3/run.mjs 2d --only sel --out 🗑️generated/pp/1`: boot PASS, all 12 sel scenarios functionally correct (selection, additive, subtractive, invertive, marquee, lasso, tiny marquee, empty click); all SLOW (effect 470-930 ms vs budget 300, machine loaded).
- `enq-who.mjs 2d`: one click enqueues `canvasPointerDown` only (before: down plus up).
- `lat-pick5.mjs 2d` shown: 871 (cold) / 503 / 394 / 705 ms (before: 575-591); noisy, shared box, no clean comparison.

READY (TS live)
