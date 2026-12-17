//! 🧪️ The ISO-only geometry action and host publication contract.
use crate::{Iso16757Command, Iso16757PlayApp, ifc_geometry_route};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactEditor, ArtifactOwnedToolJobFactory, ArtifactToolPublicationLane};

#[test]
fn geometry_action_requires_one_explicit_identifier() {
    let decode = |mut value| Iso16757PlayApp::command_from_action("exportIfcGeometry", &mut value, &mut None);
    let valid = DslValue::object(vec![("geometryId".into(), DslValue::String("box-1".into()))]);
    assert!(matches!(decode(Some(valid)), Ok(Iso16757Command::ExportIfcGeometry(value)) if value.geometry_id == "box-1"));
    assert!(decode(None).is_err());
    assert!(decode(Some(DslValue::object(vec![("geometryId".into(), DslValue::String(String::new()))]))).is_err());
    assert!(decode(Some(DslValue::object(vec![("geometryId".into(), DslValue::String("x".repeat(257)))]))).is_err());
    assert!(decode(Some(DslValue::object(vec![("geometryId".into(), DslValue::String("x".into())), ("extra".into(), DslValue::Bool(true))]))).is_err());
    assert!(Iso16757PlayApp::command_from_action("unknown", &mut None, &mut None).is_err());
}

#[test]
fn geometry_download_is_registered_as_host_only() {
    type Factory = ifc_geometry_route::IsoGeometryExportFactory;
    assert_eq!(<Factory as ArtifactOwnedToolJobFactory>::TOOL_IDS, &["exportIfcGeometry"]);
    assert_eq!(<Factory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS[0].lanes, &[ArtifactToolPublicationLane::HostOnly]);
    let proofs = Iso16757PlayApp::bounded_first_step_tool_proofs();
    assert_eq!(proofs.len(), semio_s_plugin_norm_app_surface::NORM_EDITOR_TOOL_IDS.len() + 2);
    type StepFactory = crate::step_work::StepGeometryExportFactory;
    assert_eq!(<StepFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS, &["exportStepGeometry"]);
    assert_eq!(<StepFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS[0].lanes, &[ArtifactToolPublicationLane::HostOnly]);
}

#[test]
fn step_action_requires_one_bounded_geometry_identifier() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️step-action.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let wire = serde_json::to_string(&case["args"]).unwrap();
        let args = semio_framework_pack_json::from_json_str::<DslValue>(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let result = Iso16757PlayApp::command_from_action("exportStepGeometry", &mut Some(args), &mut None);
        if case["valid"].as_bool().unwrap() {
            assert!(matches!(result, Ok(Iso16757Command::ExportStepGeometry(value)) if value.geometry_id == case["geometryId"].as_str().unwrap()), "{}", case["id"]);
        } else { assert!(result.is_err(), "{}", case["id"]); }
    }
    assert!(Iso16757PlayApp::command_from_action("exportStepGeometry", &mut None, &mut None).is_err());
    let definition = crate::create_iso16757_app();
    assert!(definition.commands.iter().any(|command| command.id == "exportIfcGeometry"));
    assert!(definition.commands.iter().any(|command| command.id == "exportStepGeometry"));
    let document = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::default();
    let config = semio_plugin::NoConfig::default();
    let result = crate::commands::export_step_geometry::handle(
        &crate::commands::export_step_geometry::ExportStepGeometry { geometry_id: "box-1".into() },
        &semio_plugin::ArtifactView::new(&document, &semio_plugin::HistoryView::empty()),
        &semio_plugin::ConfigView { snapshot: &config, window: None },
    );
    assert!(result.is_err());
}
