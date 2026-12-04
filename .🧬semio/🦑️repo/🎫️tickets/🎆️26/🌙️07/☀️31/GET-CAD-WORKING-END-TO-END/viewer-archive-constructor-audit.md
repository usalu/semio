# Viewer Archive Constructor Audit

The fresh native Viewer test passed four of five laws and failed the edited-editor archive load with `artifact store has no installed owner disposer`. The failing fixture created `CadViewerApp::new`, bound the instance, and immediately called direct archive admission. `VcsArtifactApp` is born with a pending metered owner-catalog constructor, so the direct fixture attempted to retire its initial artifact store before that constructor installed its disposer.

The production reactor gates command exchange on `store_constructor_is_pending` and drives the constructor through `advance_typed_operation_publication` before admitting commands; the existing `new_registered_app_with_members` direct-fixture helper likewise calls `settle_store_constructor` before touching the store. The CAD Viewer fixture now follows that direct-fixture lifecycle, asserting a pending constructor, nonempty paid and validated constructor receipts, and readiness before the unchanged archive load. It retains edited-child identity/byte equality and paid close assertions. No Viewer production owner was changed.

The exact warm native rerun is owned by the coordinator. This source fix has not yet been compiled or run; the prior 4/5 run remains failing evidence, not a pass.
