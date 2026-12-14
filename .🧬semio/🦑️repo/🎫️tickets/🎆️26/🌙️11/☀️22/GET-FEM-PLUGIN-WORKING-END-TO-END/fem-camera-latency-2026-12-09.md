# FEM camera latency (wheel, orbit, pan), 2026-12-09

Evidence under `🗑️generated/h1209c/` (probes in `matrix-v3/cam-*.mjs`). Environment: headless Chromium, software GL (SwiftShader), 1600x1000.

## Verdict

- The 190-390 ms the matrix reported was mostly the harness. Each probe was a screenshot (about 100 ms) plus polling, and the budget subtracted only a rough calibration.
- The apps already applied the camera locally: no guest/worker round trip per tick (zero `->w` messages during the drag in the viewers; the editor drag shows only background turns), no per-tick persistence (the 3D host reports the camera once at gesture end and sends one debounced `setCamera`).
- Real defects found and fixed: a full React and r3f re-render of the 3D scene at the start and end of every gesture (each wheel notch is a start and an end), a double paint plus a React state update per input in the 2D canvas, and a scene re-parse per paint.
- Remaining, not fixed here (editors only): shell re-render and window chrome layout after the debounced `setCamera`, per-move hover raycast while orbiting, constant empty guest turns. See "Open findings".

## Breakdown, input event to frame

Chrome trace (CDP `Tracing`, `cam-trace.mjs`), viewer3d, one wheel notch, ms after the input:

| Step | Before |
| --- | --- |
| wheel `EventDispatch` (OrbitControls dolly, `change` invalidates) | 0 to 5.8 |
| r3f render in the next animation frame (WebGL draw submit) | 5.9 to 11.9 |
| main-thread `Commit` blocked on software GL | 12.5 to 46.8 |
| `DrawFrame` / `Display::DrawAndSwap` (frame with the new camera presented, software) | 49.9 to 77 |
| React task re-rendering the whole scene (`WorldInstanceNode` x N, `PaintTexturedMesh`), blocks the main thread | 52.7 to 112.4 (59.7 ms) |
| next animation frame | 112.6 |

viewer2d, same trace: wheel handler 1.2 ms, canvas paint in the same turn, `DrawAndSwap` finished at 23 ms. The 2D viewer was never slow.

Where the CPU went (`cam-prof.mjs`, `cam-tree.mjs`, V8 profile, viewer3d):

| Gesture | React work before | After |
| --- | --- | --- |
| one wheel notch | 81 ms (62 ms in the r3f reconciler, 27 ms in `WorldInstanceNode`) | 20 ms before the projection-spec fix, instances layer no longer re-rendered after it |
| orbit drag (press, 6 moves, release) | 256 ms r3f reconcile + 23 ms DOM sync (`WorldInstanceNode` 85 ms, `PaintTexturedMesh` 34 ms) | 26 ms r3f reconcile + 23 ms DOM sync |

Cause: every host state change (`cameraNavigating`, `viewportCamera`, `userMovedFitRevision`) re-rendered `WorldInstancesLayer`, and every instance node re-rendered because its memo never matched. `new Set(...)` per render for the component ids, `new Set()` per instance, a fresh `[x, y, z]` per instance and `worldProjectionDefaults(...)` per render (a new `projectionSpec` prop) defeated the memos. Each node also rebuilt its overlay geometries on render.

## Harness measurement

Image probing (`hash` polling, `imgProbeMs` subtraction) replaced by an in-page probe, `matrix-v3/cam-probe.mjs`, installed with `context.addInitScript`:

- Input time is the capture-phase `event.timeStamp` of the first wheel or pointer event after `arm()` (includes main-thread queueing, which is what the user feels).
- Paint submit is the first WebGL draw call or 2D `fillRect`/`stroke`/`drawImage` on a canvas of at least 200x200 after the input (hooked prototypes); the next animation frame after it is recorded with one `requestAnimationFrame`. No frame loop runs unless a drag is being watched, so the probe does not change the app's demand frame loop.
- Drag watching runs an rAF loop only between press and the last move and reports frame gaps p50, p95, max and long tasks.
- Reported: `submitMs` (what the app controls, the budget metric, 50 ms) and `frameMs` (next frame, also carries the browser commit and headless software GL stall of about 35 ms). Image diffs still decide correctness; they no longer time anything.
- `wheelZoom` waits 160 ms after its before-image so the screenshot's compositor work does not leak into the timing; drag waits 24 ms (not 100 ms) between press and first move so the stall at gesture start is visible.
- New `CAMERA_FRAME_BUDGET_MS = 50` (wheel and drag checks, viewers and 3D editor `cam.*`) and `CAMERA_JANK_MS = 100` (longest frame gap during a drag must stay under it).

### viewer3d.viewer.wheel-zoom metric

Cause of "spread x1.01": the structure fills the clip after the zoom, so the spatial standard deviation saturates while the coverage grows (15617 to 18822 px). Fix `zoomRatios` in `cam-probe.mjs`: three independent ratios (spread, bounding-box diagonal, square root of pixel coverage); the effect is judged by the one farthest from 1, the return by the median one, so neither saturation nor a stray pixel flips the verdict. Result now: `zoom x1.24 (zoom in) then x1.00`. Used by `viewer.wheel-zoom` and `util.wheel-zoom`.

## Fixes

Framework renderer (shared by all FEM and other world-3d apps; live on reload):

- `🌐️World3dHost/🧱️instance-layers/🟦️.tsx`: `WorldInstancesLayer` is memoized; component id sets and merged id sets are `useMemo`; instances without selected components share `WORLD_NO_COMPONENT_IDS`; positions come from `worldInstancePosition`.
- `🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx`: shared empty set, stable position (another agent added the same helpers concurrently; one copy kept) and constant empty sets inside the node.
- `🌐️World3dHost/🔀️paint-and-projection/🟦️.ts`: `worldProjectionSpec` is a `useMemo`, so the layer keeps a stable `projectionSpec` prop.
- `🌐️World3dHost/🟦️.tsx`: the gumball handle-hit callback is a `useCallback`.
- `📐️Canvas2dHost/🗂️layers-session/🟦️.ts`: wheel, pinch and pan no longer paint inside the input (the `WasmCanvas` owner paints right after, so each input painted twice); layers are parsed once per `layersJson` string.
- `📐️Canvas2dHost/🔶️scene/🟦️.tsx`: the React camera state used by the presence overlay is published once per animation frame instead of per input event.

Camera persistence unchanged and correct: local per input, `setCamera` once, debounced 120 ms after the gesture (3D at gesture end via `onEnd`; 2D debounced per input burst).

## Results

Final matrix subset (`final-v3d`, `final-v2d`), all PASS, budget 50 ms:

| Check | Before (old image probe, h1209b) | Before (in-page, pre-fix) | After (in-page) |
| --- | --- | --- | --- |
| viewer3d wheel | 305 ms | submit 50, frame 110 | submit 10, frame 47 |
| viewer3d left drag | 384 ms | submit 19, frame 58 (frames p95 39, max 51) | submit 7, frame 43 (p95 38, max 55) |
| viewer3d shift+middle pan | 237 ms | submit 10, frame 54 | submit 30, frame 68 (press stall inside the 24 ms gap) |
| viewer2d wheel | 190-290 ms | submit 28 | submit 4, frame 25 |
| viewer2d drag | 190-290 ms | submit 3, frame 4 | submit 5, frame 6 (p95 29, max 37) |

Editors (`cam-measure.mjs`, 3 rounds, after): 2D editor wheel submit 3-19 ms, drag submit 4-42 ms (long tasks 76-102 ms inside some drags); 3D editor wheel submit 5-20 ms, drag submit 12-59 ms (long tasks 80-130 ms). Not measured before in-page for the editors; the long tasks are the open findings below.

The 3D numbers are bounded by software GL: the main thread blocks about 35 ms per WebGL frame in the browser commit, so frames run at about 24 ms per frame (p50) while dragging, not 60 fps. The app side is a 7 ms render per frame; a GPU browser will not show the stall. This is why the budget is on the draw submit and the frame gap is bounded loosely.

## Tests

- `matrix-v3/cam-metrics.test.mjs` (vitest, `cam-vitest.config.mjs`): 6 tests, the saturated-spread zoom case (coverage 15617 to 18822, spread x1.01), zoom out, no change, return by median, missing parts, latency reading. Pass: `bun x vitest run --config cam-vitest.config.mjs`.
- `🌐️World3dHost/🧪️tests/🧩️component/instance-node-props.test.ts` (bun test): 4 tests, stable position, quaternion and shared empty set per instance record. Pass. The neighbouring `hover-publication-order.test.ts` fails here without a DOM preload (pre-existing, not touched).

## Open findings (not fixed)

1. Editors, after a gesture: the debounced `setCamera` (and the `noteWorldNavigation` shell action) round-trips the guest; the reply re-renders the shell: inspection `TreeItem` x N (2 renders, 91 and 108 ms in the 3D editor), `WindowChrome/shared-border.ts` `commit` (`scrollsContent`, 22-128 ms of layout reads), `canvas.getBoundingClientRect()` after those mutations (70 ms in the 2D editor `onPointerUp`). A view-only camera change should not re-render the inspection tree or recompute window borders; needs memoized tree rows and a shared-border commit that skips when no window geometry changed.
2. 3D editor: r3f hover raycast (`handleEvent` > `intersect` > `compute`) runs on every pointer move during an orbit, about 85 ms over 8 moves. Gate it while `cameraNavigating` without losing the instance click (OrbitControls also reports start/end for a click).
3. 3D editor: 20 empty guest turns (`events: []`) and 171 worker messages in 1.3 s while idle (`cam-lat.mjs`, `v3de/wheel.txt`); viewers have none. Competes with input on the main thread.
4. Rust: nothing required for this fix; (3) is probably a guest/scheduler change that needs a wasm rebuild, not started.

## Files

Changed:
- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🟦️.tsx`
- `.../🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx`
- `.../🌐️World3dHost/🔀️paint-and-projection/🟦️.ts`
- `.../🌐️World3dHost/🟦️.tsx`
- `.../📐️Canvas2dHost/🗂️layers-session/🟦️.ts`
- `.../📐️Canvas2dHost/🔶️scene/🟦️.tsx`
- `matrix-v3/lib.mjs`, `budgets.mjs`, `checks-viewer.mjs`, `checks-core.mjs`

Added:
- `.../🌐️World3dHost/🧪️tests/🧩️component/instance-node-props.test.ts`
- `matrix-v3/cam-probe.mjs`, `cam-metrics.test.mjs`, `cam-vitest.config.mjs`
- probes: `cam-lat.mjs`, `cam-trace.mjs`, `cam-prof.mjs`, `cam-tree.mjs`, `cam-measure.mjs`, `cam-dbg.mjs`, `cam-err.mjs`

(`...` = `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`.)

# Editor follow-up (a, b, c), 2026-12-09

## Findings

- (c) Idle is already zero-turn: 0 turns in 4 s and 0 in 3 s on both editors (`cam-turns.mjs`, check `cam.turns`). The empty turns seen earlier were the tail of one camera commit. A single `setCamera` (a window-config mutation) costs the guest 185 ms + 280 ms + 40 slices of `more-work` (2.6 MB copied per slice; 81 turns in the 3D editor, 187 in the 2D editor), the reply patches re-parse the retained scenes (27 ms) and re-render the shell (`useCoreState`, inspection `TreeItem`, window-border commit). Source: `fem3d/.../🎮️commands/🎥️set-camera/🦀️.rs` returns `window_config_mutations`; every config mutation rebuilds the whole UI in the guest. The tree rows themselves are not re-rendered by it (memo comparator probe: 0 `TreeDataItemView` renders after a wheel).
- (a) Because of that, the fix on the host is to keep the commit out of the gesture: `CAMERA_SYNC_DEBOUNCE_MS` 120 to 800 (`📐️Canvas2dHost/🟢️shared`), shared by the 2D host and `World3dHost`. The old 120 ms fired between two inputs whenever the main thread was slow (CDP moves 100+ ms apart), so the 80-turn commit landed inside a drag. Camera stays local and instant per input, the commit follows a pause.
- (b) The hover raycast itself is cheap (4.4 ms per event for the Demo model; no BVH needed). The 80 ms in `handleEvent` is `compute` reading `event.offsetX`, a forced layout over the dirty shell DOM (window-chrome border commit after the press). Fix: while a drag is running the scene's pointer events are switched off (`createWorldNavigationEventGate` in `🎬️canvas/🟦️.tsx`, used by `WorldOrbitGated`): off after the second camera change of a gesture (a click and a wheel notch, which report none or one, never touch them), restored at the gesture end, restoring only what it took. Browsers already deliver one pointermove per frame, so a second per-frame coalescer would be a no-op.

## Results (headless, software GL, matrix check `cam.turns`, both PASS)

| | 3D editor | 2D editor |
| --- | --- | --- |
| turns idle (3 s) | 0 | 0 |
| turns while panning and zooming | 0 | 0 |
| turns of the commit after the pause | 26 (before 81) | 97 (before 187) |
| turns after it drained | 0 | 0 |
| longest task while moving | 50 ms (before 80-131) | 0 ms (before 76-102 for left drag, which is a marquee in 2D) |

Not met: frames p95 62-67 ms in the editors while moving (software GL plus the dirty-layout read above), and the 3D left-button orbit still shows a 120-130 ms task in `cam-measure.mjs` (press: shell re-render, `commit` of `WindowChrome` borders, forced layout in `compute`). The cause is the DOM invalidation by the chrome/border commit on press, not the camera. Tried `contain: layout style` on the host: no effect, removed.

## Needs a wasm rebuild / further work (not done)

1. Rust: a view-only camera change must not rebuild the guest UI. Make `set-camera` write a non-invalidating view lane (or skip the UI re-derivation when only a window camera changed). The 26/97 commit turns and the shell re-render after them go away with it. Not started, nothing built.
2. Shell: `WindowChrome` shared-border `commit` reads computed style for every cell per shell commit (22-128 ms); it should skip when no window geometry changed.

## Tests added

- `matrix-v3` check `cam.turns` (2D and 3D editors): 0 turns idle, 0 while moving, 0 after drain, longest task while moving at most 50 ms (`CAMERA_LONG_TASK_MS`); the probe counts `turn` posts to workers (`cam-probe.mjs`). Drag checks now also fail on a task over 50 ms.
- `🎨️r3f/🧪️tests/🚦️navigation-event-gate/gate.test.ts` (bun, 5 tests): click and wheel never touch events, a drag turns them off once and back on, foreign off state is kept.
- `🌐️World3dHost/🧪️tests/🧩️component/instance-node-props.test.ts`: layer and node are memo components (render boundary).
- `📐️Canvas2dHost/🧪️tests/🎞️camera-paint-count/paint-count.test.ts` (bun, 4 tests): wheel, pan and pinch paint 0 times in the session, commit debounce at least 500 ms.

## Extra files

`🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🟦️.tsx`, `📐️Canvas2dHost/🟢️shared/🟦️.tsx`, `matrix-v3/{cam-probe,lib,budgets,checks-core}.mjs`, probes `cam-turns.mjs`, `cam-turns2.mjs`, `cam-td.mjs`.

# Root fix round (Rust set-camera, WindowChrome commit), 2026-12-09

## Rust: not changed, and why

No Rust file was edited and nothing was built. The cause could not be pinned by reading, and a blind edit of the retained typed-operation machinery would be unverifiable here (no native target dir exists under `C:\t\cm`, the test packages are generated by the repo launcher, so a cold native build of the fem editors plus the plugin runtime was not attempted within this round).

What is established (turn dumps, `cam-turns2.mjs`, `🗑️generated/h1209c/turns2*/rows.txt`):

- One `setCamera` is one command ingress page (1646 bytes) followed by `more-work` continuation turns with empty `events`; the first two guest turns take 185 ms and 280 ms, copy 11 718 and 15 296 items (2.6 MB and 1.2 MB), then shrink to 69, 360 items. The replies carry `uiPatches: []`: the guest does not rebuild or send panels; the guest-side retained work and its copies are the cost, and the shell re-render after it is the only UI part.
- The command is `fem3d_retained_reduce` -> `set_camera::handle_window` (`🗃️retained-commands/🦀️.rs`), which only builds one `WindowConfigMutation` for the addressed window (`window_config_mutations`, publication lane `WindowConfig`), applied through `TypedWindowConfigStoreOwner::admit_begin` / `advance` (`🪟️window/🎚️config/🗄️store-owners/🦀️.rs`) in the budgeted retained-clone path. The 2D editor needs 97-187 turns for the same, the 3D editor 26-81.
- Candidates for the copies (not yet separated by measurement): the retained command inputs (`ArtifactCommandInputs`: snapshot, history, interaction, hover) built for every command although `setCamera` reads none of them; the window-config store's pack/SPR re-encode of the whole window partition per mutation; the preview-partition epoch machinery (`preview_partition_step`, `preview_epoch_close_step`) paid per publication.

Proposed design, to be done with a native profile first (a counter in `settle_registered_typed_operation`'s receipt for turns and copied items, then bisect by deleting each candidate from the path):

1. Camera is ephemeral local state: publish it on the existing `WindowTransient` lane (`FEM3D_RETAINED_PUBLICATION_CONTRACTS` already gives `setResultAnimation` that lane; the empty `🫧️transient` folders of the model windows are reserved for it) and persist it to the window config only when a gesture ends or the window closes. Native test: `setCamera` x 50 on the Demo model settles in at most 4 turns each and 0 `WindowConfig` publications until the commit command.
2. In the framework: a work that declares it reads no snapshot (`ArtifactCommandWork::needs_snapshot() -> false`) is handed no history/interaction inputs, so a window-only command stops paying for them.
3. The native test per app (2D `window-config-ownership`, 3D equivalent) asserts a bounded turn count and bounded `copied_items` per `setCamera`.

## Shared border commit: done (TS)

`🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.ts`: the 22-128 ms `commit` came from `sharedBorderCellOwner` (a `getComputedStyle` plus `scrollWidth` read for every ancestor of every cell, forcing style and layout) running again on every commit, including the commit that every pointer press, focus and hover schedules. Cell owners are now memoized per structure or geometry change (`ownerMemo`, cleared by `scheduleGeometry`, which `schedule` calls); `scheduleState` (hover, focus, press, key) keeps it, so a press repaints from the known owners and re-measures only rects. The exported `sharedBorderCellOwner` takes an optional memo; `isSharedBorderCell` is unchanged (it is used as an array callback). Test added to `shared-border.test.tsx`: 5 presses and focus changes cause 0 further `getComputedStyle` calls, a schedule causes some. The whole file passes (56/56, `matrix-v3/sb-vitest.config.mjs`, jsdom). Not re-measured in the browser editors after this change.

## Debounce

Kept at 800 ms (`CAMERA_SYNC_DEBOUNCE_MS`): the commit is still 26 (3D) to 97 (2D) turns, so it cannot yet be chosen for UX alone. Once the camera commit is cheap, 250 to 300 ms ("after the hand leaves the mouse") is the UX value.

# Drag start and end app script (cam.orbit-left), 2026-12-10

## Cause

`cam-loaf.mjs` (long-animation-frame, 3D editor, left drag) named the two sources: `dispatchDiscreteEvent` 26 ms plus a `performWorkUntilDeadline` render of 59-65 ms at the press, and `release@👻️PanelGhost/🟦️.tsx` 64 ms plus r3f `handleEvent` 68-78 ms at the release. Both are the panel ghost, not the camera:

1. A pointer drag of 4 px or more on an interaction surface (the canvas) begins a global ghost session; its release ends it. `GhostProvider` kept the flag in React state inside a context value, so every session edge re-rendered every consumer of `usePanelGhost` (each Tree with all its rows, the Ring, the dock) although they only use `begin` and `end`.
2. The edge then flips `data-ghost`, the inline `pointer-events` (inherited by the whole region) and a 150 ms opacity transition on every region, plus a global CSS rule `[data-ghost="true"] :not(...):not(...):not(:is(... *, ... *)) { scrollbar-width: none }` that matches every descendant of the shell. The next reader of layout paid for the recompute of about 2700 elements: 80 ms in one `UpdateLayoutTree` (trace: `gesturePoint` in the r3f canvas and r3f's `compute` reading `offsetX`, reasons "Related style rule" and "Animation"). That is why the camera handlers looked slow.
3. The shared border compositor treated the inline `pointer-events` write as a geometry change and re-measured and re-resolved every cell owner.

## Fix (TS, live on reload)

- `🔨️modules/🖱️ui/🧱️elements/👻️PanelGhost/🟦️.tsx`: the flag lives in a store (`createPanelGhostStore`, `setPanelGhostActive`); the context value is stable; only `GhostRegionShell` subscribes (`usePanelGhostActive`, `useSyncExternalStore`), so an edge re-renders the dimming shells and no consumer of begin/end. `usePanelGhost().active` reads live. Begin and end of an automatic drag session are queued to the next animation frame (latest wins; synchronous when the page is hidden), so the style recompute belongs to rendering and not to the drag's own pointer handlers.
- `🔨️modules/🖱️ui/🌐️globals/🎨️.css`: removed the two universal descendant rules (scrollbar hiding on everything outside the active interaction). The dimmed panels, which are the scrollers, are still covered by the `[data-dim]` rule.
- `🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.ts`: a write of the inline `style` that changes only `pointer-events`, `opacity`, `color`, `cursor`, `transition` or `visibility` (`isPaintOnlyStyleChange`, with `attributeOldValue`) is a state change, not a geometry change; no re-measure, no owner re-resolve.
- `usePanelGhostActive` exported from `framework-exports` and the `ui-react/source` entry; the providers story uses it.

## Result (headless, software GL; `cam-loaf.mjs 3d`, left drag)

| | before | after |
| --- | --- | --- |
| longest app script in a frame | 64 / 103 / 125 ms | 43 / 15 ms (matrix: 19 ms) |
| ghost release handler | 64 ms | gone (pointer-up scripts 11-16 ms) |
| `onGestureMove` forced layout | 80-110 ms | gone |
| r3f `handleEvent` forced layout at release | 52-78 ms | gone |

`node run.mjs 3d --only cam.orbit-left,cam.turns`: `cam.turns` PASS (idle 0, moving 0, drained 0, longest app script while moving 0 ms), `cam.orbit-left` has app script 19 ms max against the 50 ms target. It is still SLOW on the first-change budget (64 ms against 50 ms): the first move waits behind a scheduled React render (about 90 ms frame, mostly software-GL rendering: `render` 91 ms of it, script 15-43 ms) after the press; that is the host navigation state (`cameraNavigating`), not app script. One 115 ms long task remains in the drag; it is rendering.

## Tests

- `👻️PanelGhost/ghost-render-scope.test.tsx` (vitest, jsdom, `matrix-v3/pg-vitest.config.mjs`): three begin/end sessions re-render no consumer of `usePanelGhost` and no provider child, the region's `data-ghost` follows, the store tells subscribers once per change. 2 tests pass.
- `🗂️WindowChrome/shared-border.test.tsx` (`matrix-v3/sb-vitest.config.mjs`): paint-only style changes do not schedule geometry, a width write does; presses cause no owner re-resolution (earlier test). 57 of 57 pass.
