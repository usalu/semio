# Details window attribution

Real routing bug, TS-only fix, no Rust/wasm change.

Root cause: `WindowActionPane` (the per-window Actions rail; `setSnapshotValue` is pressed there) executed with a bare `ActionDescriptor` (`controllerId`, `action`, `args`). The funnel (`onAction` -> `inputActionWindowV1`) then fell back to `activeWindowIdRef` (focused window, `pdf.thumbnails`). That id fed the ledger label AND `resolveDispatchTarget`/`buildDispatchViewState` (`hostWindowId`, `dispatchWindowId`), so the dispatch was addressed to the focused window, not the rail's window.

Fix: `windowActionPaneNode` now stamps every rail execution with `inputActionWithWindowV1(descriptor, windowId)` (its `onAction` is typed `ShellInputActionV1`). File: `renderer/engine/elements/ShellHelpers/window-panes/🟦️.tsx`.

Test: `renderer/engine/tests/window-action-panel/🟦️.ts`, "stamps a rail execution with its own window id" (provenance.windowId equals the rail's window, wins over a different focused window). 31/31 pass via `repo test-file`.

Note: the rail lives on the window whose kind declares the action; the journey expects `s.stdio.window.snapshot-details`, so rerun it to confirm that rail is the one pressed (the first `[data-slot="window-action-pane"] [id="action.setSnapshotValue"]` match). If another window's rail carries that action, the label will name that window.

## Follow-up: every window-owned emitter (root fix)
Remaining hole: `mode-windows` handed the bare focus-resolving `onActionStable` to the utility bar, engagement/search/measures chrome, window host event handlers and the media-transport owners of each window; those emitted unstamped inputs that fell back to `activeWindowIdRef`. Body controls (`InterpretedUiNode`) and the rail were already stamped.
Fix: `windowOwnedDispatchV1(dispatch, windowId)` in `🎯️input-ledger/🟦️.ts`; `useModeWindows` builds `ownedAction(windowId)` and uses it for every chrome/media/rail/event-handler site of the primary, spawned and extra windows. Window-less global commands keep the bare dispatcher.
Law: `tests/🔬️window-action-context` gains an `emitters` fixture list (rail, body-field, utility-bar, media-transport) and a test that window-owned dispatch is attributed to the clicked window while another has focus, bare dispatch keeps focus.

## Third finding (r76): the emitter is the docked command panel, not a window
Reproduced on a private dev host (live vite source; the TS fixes are served, no restage needed). The Details journey presses `setSnapshotValue` through `pdfPaneControls.press`, which routes it as a COMMAND (`isCommand`), so the fields are `command.app.stdio-pdf…setSnapshotValue.arg.*` inside the docked panel `framework.panelTab.command.category.document` (a tree in `panel-content`, outside every `[data-window-id]`). Its dispatch is `useCommandState` -> `onActionStable({ controllerId, action, commandAddress, args })` in `🔎️command-bar/🔸️command/🟦️.tsx:84` with no provenance. `snapshot-details` declares no actions, so no rail exists for it. A window-less command correctly falls back to the focused window (`inputActionWindowV1`), which was `pdf.thumbnails`; the earlier journey passed only because Details happened to be focused.
Decision: no product change (a palette command has no owning window; naming one would be wrong). The journey now focuses the Details window before pressing (`pdf-pane-journey.ts`, click on `[data-window-id="s.stdio.window.snapshot-details"]`); the law gains a `windowless` fixture list and a test that a command-panel emitter is attributed to the focused window unless stamped.
Verification: browser `details-en` 3/3 pass with the `window=s.stdio.window.snapshot-details` regex.
