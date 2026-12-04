# Imported Mesh Stock Execution

The imported OBJ/STL path turns triangulated stock into an imported solid. Preview uses `ProcessPreviewReplay::evaluate`, and the workpiece engagement reads the same replay cache. Existing mesh-import tests cover a unit cube and include both cuts and localized error reporting.

The focused `small_centered_mesh_stock_saw_preview` regression adds 45 mm and 300 × 200 × 100 mm centered boxes in both OBJ and binary STL, the generic saw dimensions (50 mm kerf, 500 mm length and depth), analytical remaining volume, and engagement status. The cut is centered at the positive X stock edge, so its overlap is 25 mm and the independent box-volume result is `(width - 0.025) × depth × height`.

Validation is queued through `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-process-process3d-editor --test process3d_workpiece_mesh_import small_centered_mesh_stock_saw_preview -- --nocapture`. Host capacity and active swapping prevented admission; no test result is known. The test does not reproduce an exact browser pointer position; that scenario remains a separate browser proof.

## Native run outcome

The capacity-governed run exited 101 against source snapshot `sha256:76886dd4efb1`. Its 212128-token terminal buffer was truncated before the failing diagnostic was visible, so neither the cause nor any test result can be established from the returned output. The live tree changed in 146 of 176711 used files while the snapshot ran. No test retry was made.

## Captured Retry

The single retry against snapshot `sha256:07782514b23b` exited 101 before the mesh test ran. `semio-os-store-paged-one-item` failed to compile in `🧬️mutation-apply/🦀️.rs:145`: two lifetime errors require `'1` to outlive `'s` and `'s` to outlive `'static`. Full diagnostics are captured in `🗑️generated/mesh-stock-cargo-retry.log`. The dependency is outside the Process mesh scope. The native regression remains unverified.

## Live dependency inspection

After the failed snapshot, the shared live `paged-one-item/🧬️mutation-apply/🦀️.rs` changed. The diagnostic referenced a two-lifetime `Action` passed straight into the receiving closure. The live file has a single-lifetime `Action` and reconstructs its variants inside the closure, separating the original-close loan in `Call`. This addresses the exact lifetime structure in the captured diagnostic. Existing mutation-apply tests include semantics and stage laws; the live correction has not been compiled or independently verified in this investigation. No dependency source was modified here.
