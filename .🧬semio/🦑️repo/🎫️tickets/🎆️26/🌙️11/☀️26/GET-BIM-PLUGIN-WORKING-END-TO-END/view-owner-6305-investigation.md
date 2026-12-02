# Demo 6305 view owner investigation

The observed nonempty `active_utility_by_window_id` drop requires a path that loses a live `ViewModel` owner without controlled retirement. No exact source-level path has yet been proven; the WASM caller symbol is needed before changing production ownership.

## Snapshot comparison

The live tree, `bim-custody`, and `bim-receive` contain byte-identical `manifest/view-model`, reactor `surfaces/native.rs`, `runtime/ops/surface-render`, and retained-command `mounted/view-retirement`. The received snapshot changes the bridge reactor state pin; later live changes to typed operations concern presence page admission. Neither comparison establishes a view-owner fix.

## Ownership paths

`SurfaceContexts::insert` decodes the original view, projects a cloned per-role view, and places both original and projection under surface or displaced-retirement ownership; the explicit failure branches enqueue their owned views. `ScopedWindowView` explicitly returns map aliases on drop. `OriginalSurfaceRefresh` uses a view lease backed by `ArcLeaseRetirement`, which elects the last payload for a separately funded child. The retained-command compact retirement checks unique Arc ownership and rejects either nonempty ordered map; the observed seven-entry map cannot take that fast path. `plugin_render_with_document` explicitly retires the decoded view. These observations do not prove every error and cancellation path safe.

## Next discriminating check

Map the actual dropping WASM caller and inspect whether it is decode/partial conversion, surface insert/projection, command metadata owner, or a cancelled retirement cursor. A focused regression should construct a real nonempty seven-entry view, exercise that exact error or cancellation cut, and assert controlled retirement and terminal drain. No production edit or heavyweight run was made in this investigation.
