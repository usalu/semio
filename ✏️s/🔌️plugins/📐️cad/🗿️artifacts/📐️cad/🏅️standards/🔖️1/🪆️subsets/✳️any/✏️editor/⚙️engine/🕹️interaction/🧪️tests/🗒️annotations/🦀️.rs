//! 🗒️ Anchors follow their object and dimensions measure what the independent reference measures
//! (`../🧫️fixtures/🗒️annotations`).

use super::super::annotations::{anchor_at, anchor_position, annotation_shape};
use super::super::{parse_vec3, CommitScene};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName};
use semio_s_artifact_cad_cad_model::snapshot::{CadAnnotation, CadAnnotationAnchor};

fn point(value: &DslValue, key: &str) -> [f64; 3] {
    value.get(key).and_then(parse_vec3).unwrap_or_else(|| panic!("{key} is a point"))
}

fn near(found: [f64; 3], wanted: [f64; 3], what: &str) {
    assert!(found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9), "{what}: {found:?}, expected {wanted:?}");
}

fn standing(value: &DslValue) -> CadObject {
    CadObject { id: "box".into(), label: CadObjectName::literal("box"), typology: "spatial.shape.primitive.box".into(), visible: true, locked: false, origin: point(value, "origin"), orientation: None, scale: None, mesh_url: None, extent: Some(point(value, "extent")), solid_handle: None, primitives: Vec::new(), styling: Default::default() }
}

#[test]
fn anchors_and_dimensions_match_the_reference() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🗒️annotations/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let object = standing(fixture.get("object").expect("object"));
    let scene = CommitScene::new(vec![object.clone()], None);
    for row in fixture.get("anchors").and_then(DslValue::as_array).expect("anchors") {
        let anchor = anchor_at(&scene, point(row, "pick"));
        assert_eq!(anchor.object_id, row.get("objectId").and_then(DslValue::as_str).expect("object id"));
        near(anchor.fraction, point(row, "fraction"), "fraction");
        for followed in row.get("follows").and_then(DslValue::as_array).expect("follows") {
            let mut moved = object.clone();
            let yaw = followed.get("yaw").and_then(DslValue::as_f64).expect("yaw");
            moved.origin = point(followed, "origin");
            moved.orientation = Some([0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()]);
            moved.scale = Some(point(followed, "scale"));
            near(anchor_position(&CommitScene::new(vec![moved], None), &anchor), point(followed, "position"), "followed");
        }
    }
    for row in fixture.get("values").and_then(DslValue::as_array).expect("values") {
        let kind = row.get("kind").and_then(DslValue::as_str).expect("kind");
        let anchors = row.get("points").and_then(DslValue::as_array).expect("points").iter().map(|value| CadAnnotationAnchor { object_id: String::new(), fraction: [0.0; 3], point: parse_vec3(value).expect("point") }).collect();
        let annotation = CadAnnotation { id: "a".into(), model_definition_id: "spatial.shape".into(), kind: kind.into(), anchors, offset: [0.0; 3], axis: point(row, "axis"), text: String::new(), layer: String::new() };
        let value = annotation_shape(&CommitScene::default(), &annotation).and_then(|shape| shape.value()).expect("measures");
        assert!((value - row.get("value").and_then(DslValue::as_f64).expect("value")).abs() < 1e-9, "{kind}: {value}");
    }
}
