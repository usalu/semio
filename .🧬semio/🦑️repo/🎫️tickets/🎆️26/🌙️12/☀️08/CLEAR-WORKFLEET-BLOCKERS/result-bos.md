# Lane BOS result (12/11 ~17:30)

Goal: `semio-plugin-instance-dispatch` lacked the `BoundedOneShot` tool shape the dispatch callers and the FEM plugins already use.

## Done
The framework half of the bounded one-shot contract was missing entirely (only the callers and the FEM implementors existed). Added, schema-wise in the declaring crates:
- `🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs`: `ToolExecutionShape::BoundedOneShot` and `ToolExecutionContract::bounded_one_shot(..)` (same bounds as `bounded_first_step`, other shape).
- `🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs`: `ArtifactBoundedOneShotInputs<'a, A>` (command, snapshot, config, history, interaction, hover, view, window_config, operation), reexported through `tool_contract` and `semio_plugin`.
- `🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`: `ArtifactApp::bounded_one_shot_reduce` (default refuses; only tools declared `BoundedOneShot` call it).
- `🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` and `🖊️editor-app/🦀️.rs`: the editor-author seam `bounded_one_shot_reduce(&ArtifactBoundedOneShotInputs<'_, EditorApp<Self>>)` (what FEM implements) and its forwarding in `EditorApp<E>`.
- `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`: `settle_framework_reserved_admission_measured` was re-exported by `instance/🦀️.rs` and used by `🧪️testing/🧪️artifact-app-laws` but no longer defined; re-created (the plain `settle_framework_reserved_admission` now delegates to it).
No edit in the typed-command / admission / publication files (the peer's wiring was already complete). No edit in lane RTO's files.

## Verified by
- `check -p semio-plugin-instance-dispatch` (lib): Finished, 0 errors (log `🗑️generated/bos/c1.log`).
- FEM 3D editor (`--manifest-path ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.toml -p semio-s-artifact-fem-3d-editor`, log `c7.log`): the whole framework closure (action-bus, decl, instance-app, close-maintenance) now compiles; the run stops on two unrelated errors before reaching the editor crate: `semio-s-fem-app-surface` (`⚙️engine/🖥️app-surface/🦀️.rs:274,280`: `semio_framework` not linked, a peer's edit of that file) and `semio-s-artifact-stdio-contract-assembly` (`ArtifactExecutableIdentity::named` missing). No error mentions BoundedOneShot, so the FEM editor crate itself is not yet confirmed.

## Not done / blockers found on the way (not mine, written/read only)
`check --tests -p semio-plugin-instance-dispatch` still red, now for a different family: a peer is mid-removal/rework of the maintenance-unit measurement API.
1. `semio_plugin_reactor_app::note_maintenance_unit` was called by `🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs` but is defined nowhere, which broke the whole plugin lib closure (instance-app -> close-maintenance). I DELETED that call and its `let unit_before=cx.retained_progress();` (right before `let step=if matches!(unit,MaintenanceUnit::ToolOverlay)...`; the call sat after the `trail(format!("{}{}",unit.trace(),step_letter(&step)));` line: `semio_plugin_reactor_app::note_maintenance_unit(unit.trace(),unit_before,cx.retained_progress());`). Whoever re-adds the measurement family must re-add both lines. None of the sibling `take_*_costs` (maintenance unit, batch branch, preparation phase, seal traversal) exist in the tree.
2. `🧪️testing/🧪️artifact-app-laws/🦀️.rs:155` re-exports `semio_plugin_reactor_app::{take_maintenance_unit_costs, MaintenanceUnitCost}` (not defined; FEM 2D/3D `⏱️command-cost` tests use them) and `:137` imports `fixture_dispatch_steps_and_document_loading::load_paged_document` (not defined; also used by xlsx `🔌️mounted-store` tests). These break `semio-plugin-testing-laws` and with it every plugin test crate. Needs an owner: either define the three reactor items and `load_paged_document`, or drop both consumer sets.
Not run: wasm/browser, FEM tests (they need testing-laws).
