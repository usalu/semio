# FEM 3D editor orbit: shell re-render on press (2026-12-10)

## Cause

`useSurfaceActive` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌈️Surface/🟦️.tsx`) held a `useState` counter per surface and subscribed every mounted surface (every `Panel`, `WindowPane`, `ModeDockStack`, `PanelTabBar`) to every change of the one module level active root. A pointer press inside the 3D window (`document` `pointerdown` > `setSurfaceActiveRoot`) therefore bumped all surfaces at once: the whole shell tree re-rendered (Panel, ModeDockStack, CanvasImpl, Pane, WindowChrome x10-13, Icon x37, ChromeControlHint x30, DragHandle x18, PanelTabButton, TreeValueText), then the `WindowChrome/shared-border.ts` commit ran its layout reads over the changed DOM.

It was not `cameraNavigating`: that state lives in `World3dHost` (`scene-lanes`), re-renders only the host and r3f scene, and no context carries it to the shell. `noteWorldNavigation` is shell-intercepted and touches no state.

Found with `matrix-v3/cam-rr.mjs` (React DevTools hook: lists the fibers that rendered in each commit and which ones rendered with unchanged props, plus hook diffs): on press the trigger was `ModeDockStack{h2: false -> true}` (surface active), `CanvasImpl`, `WindowChrome` state.

## Fix

`useSurfaceActive` now reads `useSyncExternalStore(subscribeSurfaceActive, () => ref.current !== null && surfaceActiveRoot.current === ref.current)`. All subscribers are still notified, but React re-renders only the surfaces whose boolean flipped (the one losing and the one gaining the active root). The layout effect only registers the root element. Public signature unchanged; accessibility state (`active` stroke/`data-active`, introduction stamps) is unchanged.

Test (`🧱️elements/🌈️Surface/🧪️tests/active-subscription.test.tsx`, vitest jsdom): four mounted surfaces, a press on `b` after `a`: render counts `[a, b, c, d] = [1, 1, 0, 0]`; a second press on `b` renders nothing. With the old counter every surface renders (`[1, 1, 1, 1]`), so the law fails on the old code by construction. Existing `frame-press.test.tsx` still passes: `bunx vitest run --environment jsdom "🧱️elements/🌈️Surface"` 2 files, 2 tests.

## Before / after (3d editor, headless, software GL, orbit left drag, `matrix-v3/cam-loaf.mjs`, 3 rounds)

| | Before | After |
| --- | --- | --- |
| press commit (React) | shell wide, 14-16 ms commit, Icon x37, WindowChrome x13 | 6 ms, the stack and its chrome only |
| `appLongest` (app script per animation frame, gesture) | 50 ms (round 0), 0 and 0 | 26, 8, 16 ms |
| `onPointerDown` + `commit@shared-border` in the press frame | 14 + 6 ms (plus 47-83 ms `performWorkUntilDeadline` for the shell re-render) | 11 + 5 ms, no `performWorkUntilDeadline` in the press frame |
| row `3d.cam.orbit-left` | FAIL, app script 59-72 ms | PASS (run 1: effect 28 ms, app script 17 ms; final run: effect 14 ms, app script 0 ms) |

## Remaining (not a press/release cost)

A single shell re-render of 85-95 ms script (`FrameworkOsShellInner` state, 33 ms React commit plus the shared-border commit) still lands about 1.7 s after the release: the guest reply to the debounced `setCamera` (open finding (c) of `fem-camera-latency-2026-12-09.md`: every window-config mutation rebuilds the whole guest UI). It needs a guest (Rust) change, a wasm rebuild, so it is not touched here; it falls outside the gesture and inside the next one only when the gestures are back to back (as in `cam-loaf.mjs` rounds).

## Files

Changed: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌈️Surface/🟦️.tsx`.
Added: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌈️Surface/🧪️tests/active-subscription.test.tsx`, `matrix-v3/cam-rr.mjs`, `matrix-v3/cam-prof-ed.mjs`.

## Rows run (final, headless, after the vite restart settled; boot hangs on a 500 for the React target during the coordinator restart were retried)

- 3d, area camera: `cam.turns`, `cam.orbit-middle`, `cam.orbit-left`, `cam.pan-shift-middle`, `cam.pan-right`, `cam.orbit-left-transform` all PASS (effect 14-50 ms, app script 0-15 ms), `cam.set-camera` SKIP by design.
- 2d, area camera: `cam.turns` PASS.
- viewer3d: `viewer.wheel-zoom`, `viewer.drag-camera`, `viewer.pan-and-left-orbit` PASS (first pass under heavy machine load failed on a 120 s timeout and one 69 ms script; the rerun alone passes, app script 27-45 ms max).
- viewer2d: `viewer.wheel-zoom`, `viewer.drag-camera` PASS.
- One intermediate 3d run (before the restart) showed `pan-shift-middle`, `pan-right`, `orbit-left-transform` SLOW at 56-62 ms draw-submit with app script 8-15 ms (software GL under load); the final run passes them.
- Unit: `bunx vitest run --environment jsdom "🧱️elements/🌈️Surface"` in `🧰️framework/🔨️modules/🖱️ui`: 2 files, 2 tests pass.

READY (TS live)
