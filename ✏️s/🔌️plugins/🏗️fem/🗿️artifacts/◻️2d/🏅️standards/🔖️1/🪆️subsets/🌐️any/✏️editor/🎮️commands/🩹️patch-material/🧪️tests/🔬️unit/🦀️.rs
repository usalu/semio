use crate::context::{dispatch, fem2d_app};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_material::{PatchMaterial, handle};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotRetiring};
use semio_s_artifact_fem_2d_mutations::cold_laws::apply_cold_mutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

fn demo() -> Fem2dSnapshotRetiring {
    Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("the bundled demo fixture parses"))
}

fn emit(snapshot: &Fem2dSnapshot, payload: PatchMaterial) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&payload, &doc, &ConfigView { snapshot: &config, window: None })
}

/// 🤝️ Commands authored on the same base retain both independently edited material fields in either order.
#[test]
fn concurrent_material_fields_preserve_both_authors_intent() {
    let accepted = demo();
    let base = accepted.to_reference();
    let name = emit(&accepted, PatchMaterial { id: "steel".into(), field: "name".into(), value: "Steel S355".into() }).expect("name intent").artifact_mutations.remove(0);
    let elasticity = emit(&accepted, PatchMaterial { id: "steel".into(), field: "e".into(), value: "190000000000".into() }).expect("elasticity intent").artifact_mutations.remove(0);
    for sequence in [[&name, &elasticity], [&elasticity, &name]] {
        let mut snapshot = base.clone();
        for mutation in sequence { snapshot = apply_cold_mutation(&snapshot, mutation).expect("field replay").0; }
        let material = snapshot.materials.iter().find(|material| material.id == "steel").expect("steel");
        assert_eq!(material.name, "Steel S355");
        assert_eq!(material.e, 190000000000.0);
    }
    let mut snapshot = base.clone();
    for mutation in [&name, &elasticity] { snapshot = apply_cold_mutation(&snapshot, mutation).expect("field replay").0; }
    let inverse = semio_os_kernel::ColdMutation::inverse(&name, &base).expect("field inverse");
    for mutation in inverse.iter().rev() { snapshot = apply_cold_mutation(&snapshot, mutation).expect("inverse field replay").0; }
    let material = snapshot.materials.iter().find(|material| material.id == "steel").expect("steel");
    assert_eq!(material.name, base.materials.iter().find(|material| material.id == "steel").expect("base steel").name);
    assert_eq!(material.e, 190000000000.0);
}

#[semio_framework_async_macros::async_test]
async fn patch_material_edits_the_poisson_ratio_on_the_demo_2d() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::PatchMaterial(PatchMaterial { id: "timber".into(), field: "nu".into(), value: "0.25".into() })).await;
    let snapshot = app.snapshot_ref();
    let material = snapshot.materials.iter().find(|material| material.id.as_str() == "timber").expect("timber survives the patch");
    assert_eq!(material.nu, 0.25);
    assert_eq!(material.rho, 450.0, "every field but the edited one is carried through");
}

#[semio_framework_async_macros::async_test]
async fn patch_material_renames_without_touching_the_identity_2d() {
    let emitted = emit(&demo(), PatchMaterial { id: "steel".into(), field: "name".into(), value: "Steel S355".into() }).expect("handle");
    let [Fem2dMutation::ChangeMaterial(change)] = emitted.artifact_mutations.as_slice() else { panic!("one change-material") };
    assert_eq!(change.id, "steel", "a display-name edit may never rename the record's identity");
    assert_eq!(change.patch.name.as_deref(), Some("Steel S355"));
    assert_eq!(change.patch.e, None);
}

#[semio_framework_async_macros::async_test]
async fn patch_material_rejects_an_unknown_field_an_unparsable_value_and_a_missing_material_2d() {
    let demo = demo();
    assert!(emit(&demo, PatchMaterial { id: "steel".into(), field: "colour".into(), value: "grey".into() }).is_err());
    assert!(emit(&demo, PatchMaterial { id: "steel".into(), field: "e".into(), value: "stiff".into() }).is_err());
    assert!(emit(&demo, PatchMaterial { id: "nowhere".into(), field: "e".into(), value: "1".into() }).is_err());
}

#[semio_framework_async_macros::async_test]
async fn patch_material_with_the_current_value_emits_nothing_2d() {
    let emitted = emit(&demo(), PatchMaterial { id: "steel".into(), field: "nu".into(), value: "0.3".into() }).expect("handle");
    assert!(emitted.artifact_mutations.is_empty());
}

/// ⏱️ Same-field material edits resolve through chronological replay without restoring stale siblings.
#[test]
fn concurrent_material_same_field_last_replay_wins() {
    let accepted = demo();
    let base = accepted.to_reference();
    let first = emit(&accepted, PatchMaterial { id: "steel".into(), field: "name".into(), value: "First Author".into() }).expect("first intent").artifact_mutations.remove(0);
    let second = emit(&accepted, PatchMaterial { id: "steel".into(), field: "name".into(), value: "Second Author".into() }).expect("second intent").artifact_mutations.remove(0);
    for (sequence, expected) in [([&first, &second], "Second Author"), ([&second, &first], "First Author")] {
        let mut snapshot = base.clone();
        for mutation in sequence { snapshot = apply_cold_mutation(&snapshot, mutation).expect("chronological replay").0; }
        assert_eq!(snapshot.materials.iter().find(|material| material.id == "steel").expect("steel").name, expected);
    }
}

/// 🚫️ LAW: a Young's modulus of 0 typed into the Inspection field is refused by the command itself, and the refusal leaves no trace: no history row and no change to the document.
#[semio_framework_async_macros::async_test]
async fn a_refused_material_edit_leaves_history_and_document_untouched_2d() {
    use semio_plugin::PluginApp as _;
    let mut app = fem2d_app();
    let rows = |patch: semio_framework::kernel::HistoryPatch| patch.upserts.into_iter().map(|row| (row.seq, row.action_id, row.applied)).collect::<Vec<_>>();
    let history_before = rows(app.history_snapshot().await.expect("history"));
    let document_before = format!("{:?}", app.snapshot_ref().materials);
    let refusal = crate::context::dispatch_refused(&mut app, Fem2dCommand::PatchMaterial(PatchMaterial { id: "timber".into(), field: "e".into(), value: "0".into() })).await;
    assert!(refusal.contains("fem2d.patch.material-value"), "{refusal}");
    let history_after = rows(app.history_snapshot().await.expect("history"));
    assert_eq!(history_after, history_before, "a refused edit commits no history row");
    assert!(history_after.iter().all(|row| row.1 != "patchMaterial"), "{history_after:?}");
    assert_eq!(format!("{:?}", app.snapshot_ref().materials), document_before, "a refused edit leaves the document unchanged");
}

/// 📣️ LAW: every inadmissible material value (zero or negative modulus or density, a Poisson ratio outside (-1, 0.5), a non-finite number) is refused by the command itself with the typed `fem2d.patch.material-value` notice in English and German, and a no-op or admissible value is not.
#[test]
fn an_inadmissible_material_value_is_refused_with_a_localized_notice_2d() {
    let base = demo();
    let table = semio_framework::fault_notice_definitions(<semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dPlayApp as semio_plugin::ArtifactEditor>::fault_notices());
    assert!(semio_framework::validate_fault_notices(&table).is_empty());
    for (field, value) in [("e", "0"), ("e", "-1"), ("rho", "0"), ("nu", "0.5"), ("nu", "-1"), ("e", "NaN"), ("e", "inf")] {
        let fault = emit(&base, PatchMaterial { id: "steel".into(), field: field.into(), value: value.into() }).err().unwrap_or_else(|| panic!("{field}={value} is refused"));
        assert_eq!(fault.code.0.as_str(), "fem2d.patch.material-value", "{field}={value}");
        for (locale, expected) in [(semio_ui_locale::Locale::En, "not valid for that field"), (semio_ui_locale::Locale::De, "nicht gültig")] {
            let shown = semio_framework::fault_notice_text(&table, "fem2d.patch.material-value", fault.params.as_deref(), semio_ui_locale::Terminology::Native, locale).expect("notice");
            assert!(shown.contains(expected), "{locale:?}: {shown}");
        }
    }
    for (field, value) in [("e", "1"), ("nu", "0.49"), ("nu", "-0.9"), ("rho", "1")] {
        assert!(emit(&base, PatchMaterial { id: "steel".into(), field: field.into(), value: value.into() }).is_ok(), "{field}={value} is admissible");
    }
}
