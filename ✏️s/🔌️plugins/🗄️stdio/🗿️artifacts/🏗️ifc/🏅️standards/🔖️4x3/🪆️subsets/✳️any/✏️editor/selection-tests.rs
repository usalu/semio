//! 🎯️ IFC4x3 selection uses stable entity identities across topology and inspection.
use super::*;
use semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::inspector;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics;

#[test]
fn selected_entity_contract() {
    let case: serde_json::Value = serde_json::from_str(include_str!("selection-cases.json")).unwrap();
    let snapshot = crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
    let id = case["entityId"].as_u64().unwrap();
    let projection = semantics::project_semantics(&snapshot, id, &mut || Ok(())).unwrap();
    assert_eq!(projection.entity_type, case["entityType"].as_str().unwrap());
    assert_eq!(projection.fields.iter().find(|field| field.descriptor.id == "name").and_then(|field| field.value.as_deref()), case["name"].as_str());
    assert_eq!(projection.forward, case["forward"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect::<Vec<_>>());
    assert_eq!(projection.back, case["back"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect::<Vec<_>>());
    let topology = inspector::topology(&snapshot);
    assert!(topology.domains[semantics::DOMAIN].ordered.iter().any(|node| node.id == case["identity"].as_str().unwrap()));
    let definition = create_ifc4x3_any_editor();
    assert!(definition.interactions.iter().any(|domain| domain.id == semantics::DOMAIN));
    let window = definition.window_kinds.iter().find(|window| window.id == inspector::BODY_KEY).unwrap();
    let action=window.actions.iter().find(|action|action.id==name_cas::ACTION).expect("selected Name action");
    assert_eq!(action.staging.as_ref().and_then(|stage|stage.revision_policy),Some(semio_plugin::action_staging::StagedRevisionPolicy::Fixed));
    assert_eq!(action.staging.as_ref().map(|stage|stage.body_key.as_str()),Some(semio_plugin::action_staging::STAGED_FORM_BODY_KEY));
}

#[test]
fn ifc4x3_alignment_projects_inherited_fields() {
    let case: serde_json::Value = serde_json::from_str(include_str!("selection-cases.json")).unwrap();
    let expected = &case["alignment"];
    let snapshot = crate::io::parse_ifc4x3_step(include_str!("../🧪️fixtures/official/segmented-reference-curve.ifc")).unwrap();
    let id = expected["entityId"].as_u64().unwrap();
    let projection = semantics::project_semantics_with_subtype(&snapshot, id, crate::validation::metadata::is_subtype, &mut || Ok(())).unwrap();
    assert_eq!(projection.entity_type, expected["entityType"].as_str().unwrap());
    for key in expected["fields"].as_array().unwrap() {
        assert!(projection.fields.iter().any(|field| field.descriptor.id == key.as_str().unwrap()));
    }
    for key in ["globalId", "ownerHistory"] {
        assert_eq!(projection.fields.iter().find(|field| field.descriptor.id == key).and_then(|field| field.value.as_deref()), expected[key].as_str());
    }
    assert!(semantics::project_semantics(&snapshot, id, &mut || Ok(())).unwrap().fields.is_empty());
}

#[test]
fn selected_detail_is_read_only_and_typed_mutation_targets_the_real_entity() {
    use semio_s_artifact_stdio_contract::editing::{SnapshotDetailPathSegment as P, SnapshotDetailsProvider};
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    super::tree_probe::warm_ui();
    let case: serde_json::Value = serde_json::from_str(include_str!("selection-cases.json")).unwrap();
    let edit = &case["selectedEdit"];
    let snapshot = crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
    let projection = semantics::project_semantics(&snapshot, case["entityId"].as_u64().unwrap(), &mut || Ok(())).unwrap();
    let row = edit["ordinal"].as_u64().unwrap() as usize;
    assert_eq!(projection.row, row);
    let mut reordered = snapshot.clone();
    let mut inserted = reordered.entities[0].clone();
    inserted.id = 999;
    reordered.entities.insert(0, inserted);
    assert_eq!(semantics::project_semantics(&reordered, case["entityId"].as_u64().unwrap(), &mut || Ok(())).unwrap().row, row + 1);
    let path = vec![P::Key("entities".into()), P::Index(row), P::Key("args".into()), P::Index(edit["attribute"].as_u64().unwrap() as usize), P::Key("value".into())];
    let provider = crate::details::Ifc4x3DetailsProvider::new(&snapshot);
    assert!(provider.item_capabilities(&path).edit);
    let root = [P::Key("entities".into()), P::Index(row)];
    let tree = editing::render_snapshot_details_subtree_provider_revisioned(&provider, &root, semio_ui_contract::UiPublicationRevision(edit["revision"].as_u64().unwrap()), semio_plugin::Locale::En, IFC4X3_CONTROLLER, &semio_plugin::TreeWindows::unhosted()).unwrap();
    let output = super::tree_probe::retired_tree_serialization(tree);
    assert!(output.contains("IFCWALL"));
    assert!(!output.contains(editing::SET_SNAPSHOT_VALUE_ACTION_ID));
    let invalid = editing::SnapshotEditEvent::SetValue { path: format!("/entities/{row}/args/0/value"), value: DslValue::String("invalid".into()) };
    assert!(<Ifc4x3AnyEditor as editing::SnapshotEditingEditor>::snapshot_edit_special(&invalid, &snapshot).is_err());
    let event = editing::SnapshotEditEvent::SetValue { path: edit["path"].as_str().unwrap().into(), value: DslValue::String(edit["value"].as_str().unwrap().into()) };
    let mutations = <Ifc4x3AnyEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot).unwrap().artifact_mutations;
    assert_eq!(mutations.len(), 1);
    let outcome = protocol::ColdMutation::diff(&mutations[0], &snapshot);
    let changed = protocol::apply_diff_cold(outcome.diff(), &snapshot).unwrap();
    assert_eq!(changed.entities[row].id, case["entityId"].as_u64().unwrap());
    assert_eq!(changed.entities[row].args[2], IfcValue::String(edit["value"].as_str().unwrap().into()));
}

#[test]
fn ordinary_remove_never_silently_discards_attempted_revision_authority() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("remove-authority-refusal-cases.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let source=row["args"].to_string();
        let parsed=semio_framework_pack_json::parse(&source,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut args=Some(semio_framework_pack_json::to_dsl_value(&parsed));let mut original_fault=None;
        let result=<Ifc4x3AnyEditor as ArtifactEditor>::command_from_action(editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,&mut args,&mut original_fault);
        assert_eq!(result.is_ok(),row["accepted"].as_bool().unwrap(),"{}",row["name"]);
    }
}

#[test]
fn selected_name_opener_matches_neutral_wall_cases(){
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
 let cases:serde_json::Value=serde_json::from_str(include_str!("name-opener-cases.json")).unwrap();
 let snapshot=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
 let original=snapshot.entities.iter().find(|entity|entity.id==16).unwrap();
 for row in cases.as_array().unwrap(){
  let mut entity=original.clone();entity.id=row["entityId"].as_u64().unwrap_or(16);entity.name=row["entity"].as_str().unwrap().into();
  entity.args[2]=if let Some(name)=row["name"].as_str(){IfcValue::String(name.into())}else if let Some(unit)=row["unit"].as_str(){IfcValue::String(unit.repeat(row["repeat"].as_u64().unwrap() as usize))}else{IfcValue::Unset};
  assert_eq!(selected_name_editable(&entity,16),row["accepted"].as_bool().unwrap(),"{}",row["id"]);
 }
}

#[test]
fn selected_name_opener_binds_the_selected_entity_and_controller(){
 use semio_plugin::{plugin_app_close_prelude as ui,Buildable,UiText};
 let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();super::tree_probe::warm_ui();
 for(locale,label)in [(semio_ui_locale::Locale::En,"Edit selected Name"),(semio_ui_locale::Locale::De,"Name der Auswahl bearbeiten")]{
  let details=ui::text(ui::Label(UiText::try_from_str("details").unwrap())).try_build().unwrap();
  let output=super::tree_probe::retired_tree_serialization(selected_name_opener(16,locale,details).unwrap());
  assert!(output.contains("ifc-edit-selected-name"));assert!(output.contains(label));assert!(output.contains(IFC4X3_CONTROLLER));assert!(output.contains(name_cas::ACTION));assert!(output.contains("entityId"));assert!(output.contains("16"));
 }
}
