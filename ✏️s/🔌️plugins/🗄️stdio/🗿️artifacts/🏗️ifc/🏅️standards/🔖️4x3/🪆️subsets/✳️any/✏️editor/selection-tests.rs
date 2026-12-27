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
    assert!(window.actions.is_empty());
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
