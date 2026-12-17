//! 🧪️ Shared vectors exercise explicit static geometry admission.
use super::*;
use semio_s_artifact_norm_iso16757_model::part_2::{GeometryNode, GeometryObject};

#[test]
fn static_ifc_receipt_matches_neutral_selection_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let kind = case["kind"].as_str().unwrap();
        let names = match kind {
            "sphere" => ["radius", "extra", "extra2", "extra3"],
            "cylinder" => ["radius", "height", "extra", "extra2"],
            _ => ["width", "height", "depth", "extra"],
        };
        let values = case["dimensions"].as_array().unwrap();
        let parameters = names.into_iter().zip(values).map(|(name, value)| (name.to_string(), value.as_f64().unwrap())).collect();
        let shape = match kind {
            "reference" => GeometryNode::Reference { geometry_id: "other".into() },
            "transform" => GeometryNode::Transform { translation: [0.0; 3], rotation_deg: [0.0; 3], child: Box::new(GeometryNode::Primitive { kind: "box".into(), parameters }) },
            "boolean" => GeometryNode::Boolean { operator: semio_s_artifact_norm_iso16757_model::part_2::BooleanOperator::Union, children: vec![] },
            _ => GeometryNode::Primitive { kind: kind.into(), parameters },
        };
        let mut bindings = semio_s_artifact_norm_iso16757_model::IdMap::new();
        if case["binding"].as_bool() == Some(true) { bindings.cold_insert(names[0].into(), "parameter".into()); }
        let object = GeometryObject { id: "fixture".into(), shape: Some(shape), symbolic: None, spaces: vec![], surfaces: vec![], ports: vec![], parameter_bindings: bindings };
        let shared = crate::static_box::dimensions(&object);
        assert_eq!(shared.is_ok(), kind == "box" && case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        if case["name"] == "two-three-four" {
            let [width, height, depth] = shared.unwrap();
            assert_eq!([width, height, depth], [2.0, 3.0, 4.0]);
            assert_eq!([width, depth, height], [2.0, 4.0, 3.0]);
        }
        let result = GeometryIfcWork::selected(&object);
        assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        assert_eq!(supports_ifc_geometry(&object), result.is_ok(), "{}", case["name"]);
        if let Ok(receipt) = result {
            let text = std::str::from_utf8(receipt.as_bytes()).unwrap();
            assert!(text.contains(if kind == "cylinder" { "'SweptSolid',(#7)" } else { "IFCCSGSOLID(#7)" }));
            let entity = case["ifc"].as_str().unwrap().to_ascii_uppercase();
            assert!(text.contains(&format!("#7={entity}(")));
        }
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let parameters = [("width".to_string(), value), ("height".to_string(), 1.0), ("depth".to_string(), 1.0)].into_iter().collect();
        let object = GeometryObject { id: "nonfinite".into(), shape: Some(GeometryNode::Primitive { kind: "box".into(), parameters }), symbolic: None, spaces: vec![], surfaces: vec![], ports: vec![], parameter_bindings: semio_s_artifact_norm_iso16757_model::IdMap::new() };
        assert_eq!(crate::static_box::dimensions(&object), Err(crate::static_box::BoxFault::Invalid));
        assert!(GeometryIfcWork::selected(&object).is_err());
    }
}

#[test]
fn static_box_geometry_node_wire_matches_serde_for_camel_case_fields() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️geometry-wire.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let wire = serde_json::to_string(case).unwrap();
        let expected: GeometryNode = serde_json::from_str(&wire).unwrap();
        let actual: GeometryNode = semio_framework_pack_json::from_json_str(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(actual, expected);
    }
}
