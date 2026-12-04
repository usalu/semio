# Process Cancellation And Document Route Audit

Read-only source audit. No test, build, or browser was started. Test commands below are targeted planned invocations, not claims that a test passed in this run; require one named test to run and preserve the managed Cargo admission and locked workspace.

## Cancellation

The shared action router `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:202` dispatches `cancelTypedOperation` directly to the shared operation-cancellation service, independent of the app's typed command bridge. The Editor and Viewer progress law `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📶️progress/🦀️.rs:25` proves rendered localized buttons bind the actual controller, operation ID and generation; it does not activate that binding.

A stronger existing mounted Viewer law `👁️viewer/🧪️tests/🔬️unit/🦀️.rs:296` named `tests::viewer_retained_copy_cancel_targets_the_original_operation` admits a live Copy, dispatches `cancelTypedOperation`, settles it, and checks its clipboard and document effects. Its adjacent fixture tests wrong generation (rejected, one write), correct generation (accepted, zero writes), and no cancellation (one write). It proves shared cancellation behavior through the Process Viewer mounted owner. It does not activate the rendered Editor button or establish the cancellation effect in a mounted Editor operation; that narrower proof remains absent from the source found. The separate Editor `engagementAbort` route is not this action.

```sh
SEMIO_LANGUAGE=en repo cargo test --manifest-path '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml' --locked -p semio-s-artifact-process-process3d-viewer --lib tests::viewer_retained_copy_cancel_targets_the_original_operation -- --exact
SEMIO_LANGUAGE=en repo cargo test --manifest-path '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml' --locked -p semio-s-artifact-process-process3d-editor --test process3d_operation_progress process_workpiece_progress_exposes_exact_localized_cancellation -- --exact
```

## Whole-document replacement and import

Editor `command_from_action` accepts `setSnapshot` with nonempty JSON or document (`✏️editor/🪟️editor-impl/🦀️.rs:336-339`), then `set_snapshot::handle` parses a full `Process3dSnapshot` and emits `reset_process3d_document_effect`, a `LoadDocument` effect outside undo history (`✏️editor/🎮️commands/🗿️artifact/🦀️.rs:12-40`). The existing command-surface law verifies missing arguments are refused and the declared command bridges; representative `SetDocument` is in the command round-trip corpus. The inspected tests contain no actual valid `setSnapshot` mounted dispatch proving replacement and no actual browser open/import flow exercising this command, so its successful action-to-effect path remains a specific proof gap.

`process3d_bearbeiten_pane_smoke` has `composition::ordinary_step_and_stl_stock_fit_the_picked_model_contract`, which sends real `importModelFile` to a mounted Editor fixture, finds `LoadDocument` or `LoadOperationDocument`, decodes its binary pack and verifies imported solid volume. It proves the model-import dispatch and emitted effect, not application of that effect by the host or a `setSnapshot` action. `composition::exported_json_and_txt_documents_import_as_the_same_document` checks direct importer JSON/TXT round trips, including steps and stock; it does not dispatch the UI action or apply the emitted load. `composition::imported_cube_reopens_and_exports_using_the_same_geometry` likewise calls the importer directly, serializes and reopens its result.

```sh
SEMIO_LANGUAGE=en repo cargo test --manifest-path '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml' --locked -p semio-s-artifact-process-process3d-editor --test process3d_bearbeiten_pane_smoke composition::ordinary_step_and_stl_stock_fit_the_picked_model_contract -- --exact
SEMIO_LANGUAGE=en repo cargo test --manifest-path '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml' --locked -p semio-s-artifact-process-process3d-editor --test process3d_bearbeiten_pane_smoke composition::exported_json_and_txt_documents_import_as_the_same_document -- --exact
```

A precise next law would dispatch a valid, distinct Process snapshot into an actual mounted Editor, verify the correctly bound `LoadDocument` payload and document replacement through the host where available, and separately activate its rendered cancel binding during an admitted cancellable Editor operation. These would close Editor-specific effects; neither can be inferred solely from Viewer dispatch, the declarative binding, direct importer calls, or an `engagementAbort` law.
