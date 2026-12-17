# testing-laws imports 2026-12-15

Owners fixed:
- take_seal_traversal_costs, take_seal_windows, SealTraversalCost are defined in the canonical-edit source file, which is mounted as `semio_os_store_one_item_publication::native_source`. The testing-laws lib now re-exports them from there. Cargo.toml of the testing-laws package gained `semio-os-store-one-item-publication`.
- take_last_seal_bytes, take_preparation_phase_costs, PreparationPhaseCost stay on `store::snapshot_clone_preparation`.
- `settle_framework_reserved_admission_measured` is now re-exported from the `semio-plugin-instance-app` lib root next to the other settle functions.

Results:
- `check -p semio-plugin-testing-laws --tests`: passes.
- `check --tests -p semio-s-artifact-process-process3d-model`: fails, process3d-side only. `semio-s-artifact-process-process3d-mut-machines`, `🏭create-machine/🦀️.rs:30`: `CatalogText` has no `Display` (two E0277 errors using `self.machine.label` in `format!`). Not in kernel-replay or p3d-slot-boundaries. Downstream crates were not reached.
