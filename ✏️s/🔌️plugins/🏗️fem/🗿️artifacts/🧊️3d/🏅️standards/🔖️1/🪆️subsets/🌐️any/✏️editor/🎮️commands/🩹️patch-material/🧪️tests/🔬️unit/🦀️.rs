use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_material::*;
use semio_s_artifact_fem_3d_material::standards::v1::subsets::any::schema::mutations::replace_material;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use crate::context::dispatch;
use crate::context::fem3d_demo_app;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
#[cfg(test)] use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

fn demo() -> crate::context::Retiring<Fem3dSnapshot> {
    crate::context::Retiring::new(Fem3dSnapshot::from_reference(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue { materials: vec![semio_s_fem_material::volumetric::FemMaterialValue { id: "steel".into(), name: "Steel".into(), e: 210e9, g: 80e9, nu: 0.3, rho: 7850.0 , alpha: 0.0}], ..Default::default() }).expect("demo snapshot"))
}

fn emit(snapshot: &Fem3dSnapshot, payload: PatchMaterial) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&payload, &doc, &ConfigView { snapshot: &config, window: None })
}

/// 🤝️ Commands authored on the same base retain both independently edited material fields in either order.
#[test]
fn concurrent_material_fields_preserve_both_authors_intent() {
    let base = demo();
    let name = emit(&base, PatchMaterial { id: "steel".into(), field: "name".into(), value: "Steel S355".into() }).expect("name intent").artifact_mutations.remove(0);
    let elasticity = emit(&base, PatchMaterial { id: "steel".into(), field: "e".into(), value: "190000000000".into() }).expect("elasticity intent").artifact_mutations.remove(0);
    for sequence in [[&name, &elasticity], [&elasticity, &name]] {
        let mut snapshot = crate::context::Retiring::new(base.clone());
        for mutation in sequence { snapshot = crate::context::applied(&snapshot, mutation); }
        let material = snapshot.materials.iter().find(|material| material.id.as_str() == "steel").expect("steel");
        assert_eq!(material.name.as_str(), "Steel S355");
        assert_eq!(material.e, 190000000000.0);
    }
    let mut snapshot = crate::context::Retiring::new(base.clone());
    for mutation in [&name, &elasticity] { snapshot = crate::context::applied(&snapshot, mutation); }
    let inverse = protocol::ColdMutation::inverse(&name, &*base).expect("field inverse");
    for mutation in inverse.iter().rev() { snapshot = crate::context::applied(&snapshot, mutation); }
    let material = snapshot.materials.iter().find(|material| material.id.as_str() == "steel").expect("steel");
    assert_eq!(material.name, base.materials.iter().find(|material| material.id.as_str() == "steel").expect("base steel").name.clone());
    assert_eq!(material.e, 190000000000.0);
}

#[semio_framework_async_macros::async_test]
async fn patch_material_edits_one_property_on_the_live_demo_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::PatchMaterial(PatchMaterial { id: "concrete".into(), field: "nu".into(), value: "0.25".into() })).await;
    dispatch(&mut app, Fem3dCommand::PatchMaterial(PatchMaterial { id: "concrete".into(), field: "name".into(), value: "C35/45".into() })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let material = snapshot.materials.iter().find(|material| material.id.as_str() == "concrete").expect("concrete");
    assert_eq!((material.nu, material.name.as_str(), material.e), (0.25, "C35/45", 33e9));
    assert!(emit(&snapshot, PatchMaterial { id: "concrete".into(), field: "e".into(), value: "soft".into() }).is_err());
    assert!(emit(&snapshot, PatchMaterial { id: "concrete".into(), field: "colour".into(), value: "grey".into() }).is_err());
    assert!(emit(&snapshot, PatchMaterial { id: "concrete".into(), field: "nu".into(), value: "0.25".into() }).expect("handle").artifact_mutations.is_empty());
}

/// ⏱️ Same-field material edits resolve through chronological replay without restoring stale siblings.
#[test]
fn concurrent_material_same_field_last_replay_wins() {
    let base = demo();
    let first = emit(&base, PatchMaterial { id: "steel".into(), field: "name".into(), value: "First Author".into() }).expect("first intent").artifact_mutations.remove(0);
    let second = emit(&base, PatchMaterial { id: "steel".into(), field: "name".into(), value: "Second Author".into() }).expect("second intent").artifact_mutations.remove(0);
    for (sequence, expected) in [([&first, &second], "Second Author"), ([&second, &first], "First Author")] {
        let mut snapshot = crate::context::Retiring::new(base.clone());
        for mutation in sequence { snapshot = crate::context::applied(&snapshot, mutation); }
        assert_eq!(snapshot.materials.iter().find(|material| material.id.as_str() == "steel").expect("steel").name.as_str(), expected);
    }
}

/// 🚫️ LAW: a Young's modulus of 0 typed into the Inspection field is refused by the command itself, and the refusal leaves no trace: no history row and no change to the document.
#[semio_framework_async_macros::async_test]
async fn a_refused_material_edit_leaves_history_and_document_untouched_3d() {
    let mut app = crate::context::fem3d_app();
    let id = app.snapshot().expect("snapshot").materials[0].id.as_str().to_string();
    let rows = |patch: semio_framework::kernel::HistoryPatch| patch.upserts.into_iter().map(|row| (row.seq, row.action_id, row.applied)).collect::<Vec<_>>();
    let history_before = rows(semio_plugin::PluginApp::history_snapshot(&mut app.0).await.expect("history"));
    let document_before = format!("{:?}", app.snapshot().expect("snapshot").materials);
    let refusal = crate::context::dispatch_refused(&mut app, Fem3dCommand::PatchMaterial(PatchMaterial { id, field: "e".into(), value: "0".into() })).await;
    assert!(refusal.contains("fem3d.patch.material-value"), "{refusal}");
    let history_after = rows(semio_plugin::PluginApp::history_snapshot(&mut app.0).await.expect("history"));
    assert_eq!(history_after, history_before, "a refused edit commits no history row");
    assert!(history_after.iter().all(|row| row.1 != "patchMaterial"), "{history_after:?}");
    assert_eq!(format!("{:?}", app.snapshot().expect("snapshot").materials), document_before, "a refused edit leaves the document unchanged");
}

/// 📣️ LAW: every inadmissible material value (zero or negative modulus or density, a Poisson ratio outside (-1, 0.5), a non-finite number) is refused by the command itself with the typed `fem3d.patch.material-value` notice in English and German, and a no-op or admissible value is not.
#[test]
fn an_inadmissible_material_value_is_refused_with_a_localized_notice_3d() {
    let base = demo();
    let table = semio_framework::fault_notice_definitions(<semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp as semio_plugin::ArtifactEditor>::fault_notices());
    assert!(semio_framework::validate_fault_notices(&table).is_empty());
    for (field, value) in [("e", "0"), ("e", "-1"), ("g", "0"), ("rho", "0"), ("nu", "0.5"), ("nu", "-1"), ("e", "NaN"), ("e", "inf")] {
        let fault = emit(&base, PatchMaterial { id: "steel".into(), field: field.into(), value: value.into() }).err().unwrap_or_else(|| panic!("{field}={value} is refused"));
        assert_eq!(fault.code.0.as_str(), "fem3d.patch.material-value", "{field}={value}");
        for (locale, expected) in [(semio_ui_locale::Locale::En, "not valid for that field"), (semio_ui_locale::Locale::De, "nicht gültig")] {
            let shown = semio_framework::fault_notice_text(&table, "fem3d.patch.material-value", fault.params.as_deref(), semio_ui_locale::Terminology::Native, locale).expect("notice");
            assert!(shown.contains(expected), "{locale:?}: {shown}");
        }
    }
    for (field, value) in [("e", "1"), ("nu", "0.49"), ("nu", "-0.9"), ("rho", "1")] {
        assert!(emit(&base, PatchMaterial { id: "steel".into(), field: field.into(), value: value.into() }).is_ok(), "{field}={value} is admissible");
    }
}
