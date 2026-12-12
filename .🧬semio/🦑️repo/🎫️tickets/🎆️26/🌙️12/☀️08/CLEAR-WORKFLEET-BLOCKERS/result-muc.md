# Lane MUC result (12/11 ~19:35)

Goal: finish the half-landed maintenance-unit cost measurement API so `semio-plugin-testing-laws` and its consumers (FEM 2D/3D `command-cost`, xlsx `mounted-store`) compile.

## Done
Re-grep first: nothing had landed. Reconstructed from the consumers and the FEM tickets (`fem-command-cost-2026-12-09.md`):
- `semio-plugin-reactor-app` (`⚛️reactor/🏃️runtime/📥️staging/🔌️reactor-app/🛠️runtime-helpers/🦀️.rs`): `MaintenanceUnitCost {steps, copied_items, copied_bytes}`, thread-local table keyed by unit trace, `note_maintenance_unit(unit, before, after)` (adds one step plus the retained-progress delta), `take_maintenance_unit_costs()` (drains, most expensive unit first).
- Ladder (`🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs`): BOS's two deleted lines restored (`let unit_before=cx.retained_progress();` before `let step=if matches!(unit,MaintenanceUnit::ToolOverlay)...`; `note_maintenance_unit(unit.trace(),unit_before,cx.retained_progress());` after the `trail(...)` line).
- testing-laws fixture loading file: `load_paged_document` (+ private `folder_archive_bytes`): frames the version-1 memberless archive, seals it with SHA-256, pages it through `PagedDocumentArchiveIngress` one 4 KiB page per renewed fixture turn, then `begin_paged_document_archive_load` and `settle_document_archive_load`. `Cargo.toml` of testing-laws gained `semio-framework-hash`.
- Further missing siblings the FEM tests needed (found by compiling them): `take_action_turn_gates` (per-advance silent-gate names recorded in `dispatch_fixture_action`, drained by the new fn; semantics from `fem-action-source-admission-2026-12-10.md`), and re-exports in testing-laws of the already-existing store ledgers (`take_batch_branch_costs`/`BatchBranchCost` from engine-bundle; `take_preparation_phase_costs`/`PreparationPhaseCost`, `take_seal_traversal_costs`/`SealTraversalCost`, `take_seal_windows`, `take_last_seal_bytes` via `store::snapshot_clone_preparation`).

## Verified by
- `check --tests -p semio-plugin-instance-dispatch`: Finished, exit 0 (after maintenance-unit API + `load_paged_document`).
- `check -p semio-plugin-testing-laws`: Finished, exit 0 (with the batch/preparation/seal re-exports).
- NOT re-verified after the last two edits (`take_action_turn_gates`, restoring the re-exports and the `load_paged_document` re-export, which a stale blind put had reverted in `🧪️artifact-app-laws/🦀️.rs` at ~18:40; re-applied and checked in the tree): blocked by a peer half-edit, `semio-os-store-document` `📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs:124` calls `turn_quote_verdict` with 5 args (fn takes 4).

## Not done
- FEM 3D/2D `command-cost` tests and xlsx `mounted_store` NOT run. xlsx was blocked by `🔢️numeric/🦀️.rs:7` (`#[path="range-expression.rs"]`, file absent: peer mid-edit); FEM 3D compiled up to the testing-laws surface (all my findings above) and is now blocked by the store-document error. `load_paged_document` is therefore written, compiled in the laws crate, but never executed; if the archive-ingress turn accounting is refused, the first run of xlsx `mounted_store` will show it.
- 2D command-cost not compiled (same laws surface; no extra missing names expected).
