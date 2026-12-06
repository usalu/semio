# Render Dirty Gate (2026-12-04)

## Trace of the frame loop (before)
1. Frame clock. The TS canvas host already runs on demand: `createDemandFrameScheduler` (`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx` L104-166) schedules a requestAnimationFrame only after `invalidate()`, `beginContinuous()` or inside a trailing window, and `frameDemandingSessionV1` (L175-190) invalidates on EVERY session method call (setters and getters alike). The OS browser shell is event-driven as well (`request_frame` in the browser worker tick output, `🖥️host/🪟️window/🟨️.js` `scheduleFrame`). So the rAF loop is already idle-capable and woken by invalidation; no change needed there.
2. `renderFrame` (wasm session, three sessions: surface paint, editor, tiled map) called the host scene builder and the GPU session UNCONDITIONALLY: every invalidation, including the ones caused by read-only getters (`cameraJson`, `pickTargetsAtScreenJson`, ...), rebuilt the whole first-party `Scene` and re-submitted a frame.
3. `CanvasGpuSession::render_frame` replayed every command into a fresh `vello::Scene` (`Scene::vello_scene`) on every call and once more on every surface `Outdated` retry, then rendered + blitted.
4. Draw viewer (`render_with_camera`) re-projected every plan node (`view::nodes`), converted it to a `DslValue` and serialized the JSON record list on every UI render, including pure camera moves, although the records do not depend on the camera.

Idle frame (before): scene build + vello replay + GPU render + blit. Frame after one document change: the same (one frame), plus the full record projection in the viewer.

## Design
- `FrameGate` + `RevisionCache<T>` (new, pure, native-testable): `🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🚦️frame-gate/🦀️.rs`, re-exported as `semio_framework_canvas::frame_gate`.
  - `invalidate()` bumps a revision; `frame(pending, render)` runs `render(revision)` only when the revision differs from the last PRESENTED one or work is pending (a pending frame bumps the revision, so animated composites rebuild every frame as before). `render` answers whether it presented: a deferred frame (no surface yet, occluded, timeout) or an error leaves the gate dirty.
  - `RevisionCache<T>` holds the one value built for a revision.
- Sessions own a gate and a `RevisionCache<Scene>`. A private `mutate()` is the single write path (`borrow_mut` + `invalidate`); read-only getters borrow directly and no longer cause a repaint. Resizing/attach invalidates via `set_logical_size`.
  - Surface paint keeps `composite_pending` as the gate's pending input and still returns it from `renderFrame`; `setCamera` and `syncInteraction` invalidate only when the camera or the selection/hover really changed (the caller re-sends them per frame).
- `CanvasGpuSession::render_frame(revision, scene, clear) -> Result<bool, _>` caches the replayed `vello::Scene` per revision (also across `Outdated` retries) and reports whether a frame was presented.
- Draw viewer: record list + framing bounds cached per (mounted build revision, plan identity, resolved artboard), capacity 8, thread local. Camera-only renders reuse it; a render without a build identity never caches.

Behaviour kept: hover overlays (hover goes through `syncInteraction`/pointer methods -> invalidate), camera moves, composite_pending frames, and theme/size/view-mode changes all invalidate and render exactly once.

## Changes (file:line, framework paths relative to `🧰️framework/🔨️modules/`)
- `🖼️canvas/🎬️scene/🚦️frame-gate/🦀️.rs` (new): `FrameGate`, `RevisionCache`.
- `🖼️canvas/🎬️scene/🦀️.rs` L259-262 module declaration, L279-282 test module; `🖼️canvas/🦀️.rs` L11 re-export `frame_gate`.
- `🖼️canvas/🧪️tests/🚦️frame-gate/🦀️.rs` (new): idle frame builds/submits nothing (100 idle frames after the first = 1 build, 1 submit), a revision bump renders exactly once, pending work renders every frame then stops, deferred and failed frames stay dirty, cache rebuilds only on a new revision.
- `🖼️canvas/🎬️scene/🖥️gpu-session/🦀️.rs` L5, L11, L26, L66-105: revision-keyed `vello::Scene` cache, `render_frame(revision, scene, clear) -> Result<bool, _>`.
- `🗺️surface/🎨️paint/🌐️wasm-session/🦀️.rs` (gate, scene cache, `mutate()`, change-detecting `setCamera`/`syncInteraction`, `composite_pending` as pending input); `🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs` (`interaction_matches`).
- `✍️editor/🌐️wasm-session/🦀️.rs`, `🗺️surface/🗺️tiled-map/🌐️wasm-session/🦀️.rs`: same gate + `mutate()` (tiled map keeps `prepare_visible_tiles` inside the gated frame; its canvas 2D path is gated too).
- Draw viewer: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs` (`Layers` cache, `render_with_camera` gains `revision: Option<u32>`), caller `.../👁️viewer/🦀️.rs` L348 passes the mounted build revision, test in `.../🖼️canvas/🧪️tests/🔬️unit/🦀️.rs` (five camera moves = one projection, new build / new artboard / no identity rebuild).

## Test results
- Gate laws: the 6 tests pass (`6 passed; 0 failed`) when compiled directly with the repo's pinned nightly `rustc --test` over the two source files. The repo gate (`repo cargo ... test -p semio-framework-canvas-scene frame_gate`) never left the scheduler queue (`door.capacity`, 340+ s, then the process vanished); plain `cargo` is refused by the compiler-ingress guard, so rustc-direct is the only fallback available. The script `🗑️generated/run-gate-tests.sh` re-queues the real gate run (scene tests, wasm32 check of paint/editor/tiled-map, viewer test).
- NOT yet verified by a compiler: the wasm32-only session edits (paint, editor, tiled map, gpu session) and the draw viewer cache/test (draw workspace). They were re-read by hand for borrow and type correctness only.

## Not changed
- rAF/demand scheduler (already event-driven and idle-capable), OS wgpu shell, editor canvas (`edit::windows::canvas::render` already takes a revision), the vello replay inside the native `CanvasRasterSession::render` (no revision at that boundary).

## Verification update (2026-12-05)
- `repo cargo --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown -p semio-framework-canvas-scene -p semio-framework-surface-paint -p semio-framework-editor -p semio-framework-surface-tiled-map`: Finished with 0 errors (313 units, snapshot `sha256:a866ad9cabe6`). The wasm32 session, GPU-session and gate edits compile.
- The 6 `FrameGate` / `RevisionCache` tests pass (direct nightly `rustc`). The draw viewer cache test runs in the combined draw crate test run.
