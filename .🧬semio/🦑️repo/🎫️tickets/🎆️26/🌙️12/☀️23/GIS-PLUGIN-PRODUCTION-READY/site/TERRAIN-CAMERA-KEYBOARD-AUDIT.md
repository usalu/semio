# Terrain viewport keyboard camera audit

Read-only source review of the reported staged and rebuilt host behavior: focused Terrain view retained identical camera JSON after Alt+Right and Right, while PageUp changed it. No browser, test or product modification was performed.

`🌐️World3dHost/🟦️.tsx:505-539` owns the focusable group and advertises the localized `WORLD_CAMERA_KEYBOARD_HINT_V1`. Its capture handler gives unmodified arrow keys to selected-object nudge when enabled and selection is nonempty. The bubble camera handler requires the event target to equal the group itself, no Control or Meta, an absent Alt or an arrow key, and a key that is not bound, prevented or composing. Alt bypasses nudge. A qualifying arrow calls `worldKeyboardCameraV1`, `adoptViewportCamera(next, true)`, and `dispatchWorldCameraDebounced(next)`.

`🌐️World3dHost/⌨️keyboard/🟦️.ts:38-75` computes 15° arrow orbit and one-tenth-distance Shift-arrow pan. It has no PageUp camera case. The DOM exposes two different states: `data-viewport-camera-json` serializes the adopted local viewport state; `data-camera-json` serializes the incoming scene camera. The local update is immediate; the debounced setCamera dispatch is conditional on camera-sync context and may be coalesced. Comparing only the incoming scene attribute cannot establish whether the local action ran.

The observed identical viewport attribute does not by itself identify why the path did not run or whether a later update reverted it. Capture the actual event target and active element, modifier flags, `defaultPrevented` during window/document capture and host bubble, active selection and configured binding match; sample the viewport attribute immediately and later. This distinguishes another owner consuming the event, target not being the group, a matched app binding, and a local update followed by rollback. PageUp must be traced separately. No definite cause is claimed here.

## Instrumented outcome

Loopback run `20261231T201905532Z-55441-xi64bb` on the instrumented rebuilt host established that Three OrbitControls `_handleKeyDown`, through the bridge, cancelled focused-viewport Alt+ArrowRight and Alt+Shift+ArrowUp before the World3dHost bubble handler. PageUp was handled by the custom R3F zoom path. Build recovery owns the fix; this observation does not establish a corrected-candidate result.
