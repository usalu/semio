# Surface paint source admission

The managed browser build reported 4,630 active lines against the 4,000 limit on its release snapshot. Live `repo limits` reports the host test closure at 6,559 active lines and 349,847 source bytes against limits of 4,000 and 262,144, respectively. The 1,493-line aggregated test module is the largest constituent. Its tests access private internals including host composite output, document layers, paint buffers, and gesture state, so moving it wholesale to a separate crate would require widening the API or redesigning the tests.

The live tree contains an apparent foreign split in progress: `🕹️navigation-tool/🦀️.rs` imports `semio_framework_surface_paint_auto_pick` and `semio_framework_surface_paint_zoom`, but neither corresponding package manifest exists, and the paint root does not wire navigation-tool. Completion requires the new crates and workspace/lock registration, paint dependencies and module wiring, preserved public exports, and a fresh admission/build check. No paint source was changed in this investigation.

## Model extraction

The paint model child crate now owns the existing document parser, retained compositor, upload queue, paint error, and pure tool helpers. RasterHost retains its API and host operations; the error type is reexported and the image key constructor is shared. The original source modules remain in their domain folders, referenced by the model crate. Ten lockfiles carrying paint were updated only to include the new package and edge.

`repo limits` now reports 5,913 lines for the host test closure (previously 6,559) and no missing-lock findings. The release closure is estimated below 4,000 from the previous 4,630-line snapshot and 646-line reduction; a fresh production admission and compilation are required. The host test closure remains above both its line and byte thresholds and its private tests were not widened. A canonical offline Hub lock check is running; no full Wasm build was started by this worker.

Offline Hub lock validation completed successfully: repo cargo update --workspace --offline locked zero packages, and the generated result was byte-identical to the live Hub lock. Generated validation output was removed. Compilation and a fresh production admission remain pending.
