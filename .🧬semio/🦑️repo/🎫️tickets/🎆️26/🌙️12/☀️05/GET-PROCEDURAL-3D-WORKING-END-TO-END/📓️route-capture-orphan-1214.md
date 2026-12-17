# 🪤️ Orphaned Host-Event Route Capture Deadlocks Example Switches (2026-12-14)

## Symptom

After the four-guest rebuild with the typed-operation spin fix (see `📓️typed-spin-wake-1214.md`):

- The default example (Hexagonal Mushroom Column) evaluates all 7 nodes in about 2 s. Before the fix it took more than 40 s.
- Mount, examples and inspection pass in English and German, 2 runs each.
- Evaluate-mesh-workbench, evaluate-box-fillet, edit, undo-redo and export fail every run. Each journey first switches the example through the fixture combobox.

The `g3d-example-switch.ts` timeline for Mesh Workbench:

```
t+0.2s  previous example's rows (ExtrudeCurve Computing)
t+4.6s  Inset/Extrusion Evaluated, MeshBox Computing, InsetMeshFaces/ExtrudeMeshFaces/AnalyzeMesh/FacetedBRepFromMesh Queued
…       no change for the remaining 20 s
```

## Evidence

The diagnostics are in `🗑️generated/example-switch-diag.log`, captured with `G3D_DIAG=1` and `SEMIO_RUNTIME_DIAGNOSTICS`.

- 13,591 reactor more-work turns read `gate=shared-source-pending:route-cache-busy`. The streak grows without bound: 15,344 at t+28 s, with sources `command_ingress` and `extension_invocation`.
- The silent-unit detail reads `command idle=false shared pending=true route cache=true`.
- The first silent gate wins. A command poll whose first gate is `route-cache-busy` therefore failed the lease claim with the unnoted reason `lease-source-pending`. That reason means the lease has no holder and the source is pending. Neither `lease-other-holder` nor `lease-decoder-unbound` appears.
- Just before the stall, a command finished with `effects=2` and released the lease, and the route cache was still busy.

## Root Cause

The host-event route cache (`HostEventRoutes::capture`, `📜️declaration/📨️emission/🛂️metadata/🔗️view/routing.rs`) is advanced only by the lane that holds the command lease (`Lease`, `🧵️instance/📨️dispatch/📥️staging/📣️host-event-routing/🦀️.rs`). Once that holder left mid-capture, three conditions formed a closed cycle:

1. `cache_busy()` is part of `shared_command_source_pending()`.
2. `Lease::arbitrate` grants nobody while the source is pending, so every command lane queues forever.
3. The background settle (`background_host_event_step` → `routes.settle_capture`) is the one owner that abandons a stale capture. It ran only when `routes.runnable(active_action)`, and `active_action` is again `shared_command_source_pending()`. In addition, `routes.pending()` does not count a busy cache.

No lane could ever move the capture, so the instance spun on command ingress.

## Fix

- `Lease::held()` reports whether any lane holds the lease, whatever is queued.
- In the idle path (`🔌️plugin-app-impl/🦀️.rs`), a busy route cache whose lease nobody holds (`orphaned_capture`) now admits the background host-event step. That step's `settle_capture` closes the stale capture (`phase=5`), the shared source stops pending, and the head of the lease queue is granted.
- New law script `aHolderReleasedMidCaptureLeavesItsQueuedLanesWithoutAHolder` and op `held` in the lease fixture `📣️host-event-routing/🧪️tests/🔣️.json`.

## Verification

- `semio-plugin-instance-dispatch` lease laws (native).
- Rebuild the procedural guest, reactivate, rerun `g3d-example-switch.ts mesh-workbench` and `g3d-journeys-all.sh`.
