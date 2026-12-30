# iso16757, second round (25 December)

Third round (named crates): 221 passed, 12 failed; no incremental red; the editor unit tests with the STEP laws ran. Packs demo, broken and ifc-box are blessed by a later queue item; no golden scene taken.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `handcrafted_tests::symbolic_geometry_draft_imports_and_removes_a_symbol` | {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility" |
| integration | `handcrafted_tests::the_symbolic_preview_is_a_second_diagram_of_the_same_object` | geometry window: PluginAssemblyError { code: "ui.fixed-capacity", message: "fixed UI admission failed at panel-tree.indexed-body-ledger", original: None } |
| semio_s_artifact_norm_iso16757_editor | `commands::export_step_geometry::tests::selected_box_topology_admission_keeps_its_original_source_and_cancels` | called `Result::unwrap()` on an `Err` value: OriginalTurnFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Value(Va |
| semio_s_artifact_norm_iso16757_editor | `live_acceptance::every_selectable_row_and_drawn_entity_has_a_properties_section` | selections without a properties section: document 0: 'prop-dn' from ["prop-dn", "catalogue.products[id=product-cv].variants[id=variant-50].propertyValues[0]"] |
| semio_s_artifact_norm_iso16757_editor | `sibling_keys::every_window_is_drawn_at_every_viewport_height` | window: PluginAssemblyError { code: "ui.fixed-capacity", message: "norm UI label admission failed", original: None } |
| semio_s_artifact_norm_iso16757_editor | `catalogue_download::tests::the_mounted_download_equals_the_batch_export_or_names_its_reason` | returned lease: ValueError { kind: InvariantViolated, message: "snapshot read lease is no longer registered", scope: None, retained_progress: RetainedCloneProgress { copied_items: 0, copied_bytes: 0,  |
| semio_s_artifact_norm_iso16757_editor | `commands::export_ifc_geometry::tests::the_mounted_download_is_the_receipt_or_names_its_reason` | returned lease: ValueError { kind: InvariantViolated, message: "snapshot read lease is no longer registered", scope: None, retained_progress: RetainedCloneProgress { copied_items: 0, copied_bytes: 0,  |
| semio_s_artifact_norm_iso16757_editor | `sibling_keys::stacked_notes_and_drafts_project_without_equal_sibling_keys` | geometry shows iso16757-symbolic.guidance: {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{} |
| semio_s_artifact_norm_iso16757_editor | `commands::export_step_geometry::tests::selected_box_session_writes_its_text_under_the_same_source` | called `Result::unwrap()` on an `Err` value: OriginalTurnFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Value(Va |
| semio_s_artifact_norm_iso16757_editor | `step_work::tests::the_mounted_download_is_one_solid_box_or_names_its_reason` | returned lease: ValueError { kind: InvariantViolated, message: "snapshot read lease is no longer registered", scope: None, retained_progress: RetainedCloneProgress { copied_items: 0, copied_bytes: 0,  |
| semio_s_artifact_norm_iso16757_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 5 twin findings: demo: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "missing field 'type5'", span: TextSpan { line: 1, column: 1, length: 0 }, expected: None  |
| semio_s_artifact_norm_iso16757_inferences | `remedies::every_remedy_button_helps_its_check` | { "iso16757.1.5.3.enum": "iso16757.1.5.3.enum.series:series-cv.prop-dn after $.dictionary.properties.0.valueConstraints.0.allowedValues.0: an option is no number catalogue.productSeries[id=series-cv]. |

# ISO 16757, new state (25 December), frozen run

Left out of the frozen build (foreign exchange rework, needs a newer plugin framework): the modules `ifc_source`, `ifc_admission`, `ifc_output` of the editor and therefore

- `✏️editor/📤️ifc-admission/🧪️tests/🦀️.rs` (test target `ifc-admission`, removed from the frozen editor `Cargo.toml`),
- `✏️editor/📤️ifc-output/🧪️tests/🦀️.rs` and any test inside `📤️ifc-source` (not mounted without their module).

The STEP fix (step-work, step-session, export-faults, box-session epoch patch) is in.
