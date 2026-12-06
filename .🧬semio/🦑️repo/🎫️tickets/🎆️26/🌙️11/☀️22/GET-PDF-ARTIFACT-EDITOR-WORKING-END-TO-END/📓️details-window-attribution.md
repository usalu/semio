# Details window attribution

Real routing bug, TS-only fix, no Rust/wasm change.

Root cause: `WindowActionPane` (the per-window Actions rail; `setSnapshotValue` is pressed there) executed with a bare `ActionDescriptor` (`controllerId`, `action`, `args`). The funnel (`onAction` -> `inputActionWindowV1`) then fell back to `activeWindowIdRef` (focused window, `pdf.thumbnails`). That id fed the ledger label AND `resolveDispatchTarget`/`buildDispatchViewState` (`hostWindowId`, `dispatchWindowId`), so the dispatch was addressed to the focused window, not the rail's window.

Fix: `windowActionPaneNode` now stamps every rail execution with `inputActionWithWindowV1(descriptor, windowId)` (its `onAction` is typed `ShellInputActionV1`). File: `renderer/engine/elements/ShellHelpers/window-panes/🟦️.tsx`.

Test: `renderer/engine/tests/window-action-panel/🟦️.ts`, "stamps a rail execution with its own window id" (provenance.windowId equals the rail's window, wins over a different focused window). 31/31 pass via `repo test-file`.

Note: the rail lives on the window whose kind declares the action; the journey expects `s.stdio.window.snapshot-details`, so rerun it to confirm that rail is the one pressed (the first `[data-slot="window-action-pane"] [id="action.setSnapshotValue"]` match). If another window's rail carries that action, the label will name that window.
