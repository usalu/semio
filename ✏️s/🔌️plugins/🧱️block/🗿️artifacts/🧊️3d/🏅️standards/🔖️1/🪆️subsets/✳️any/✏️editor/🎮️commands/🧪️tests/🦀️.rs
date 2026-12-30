//! 🧭️ Turning, dropping, framing and metadata against the manipulation fixture its Three.js oracle also reads.

use crate::metadata::{attribute_line, author_line, metadata_mutations, rule_line};
use crate::selection::{drop_mutations, focus_camera, rotate_mutations, standard_camera};
use protocol::ColdMutation as _;
use semio_framework_pack_json::{from_json_str, parse, JsonMemberPolicy, Value};
use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexKind};
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCamera3d, BlockCompatibilityRule, BlockRepresentation};

fn fixture() -> Value {
    parse(include_str!("../../🧪️tests/🧫️fixtures/🧭️manipulation.json"), JsonMemberPolicy::Reject).unwrap()
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn rows<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).unwrap()
}

fn numbers(value: &Value, key: &str) -> Vec<f64> {
    rows(value, key).iter().map(|number| number.as_f64().unwrap()).collect()
}

fn triple(value: &Value, key: &str) -> [f64; 3] {
    let numbers = numbers(value, key);
    [numbers[0], numbers[1], numbers[2]]
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    rows(value, key).iter().map(|entry| entry.as_str().unwrap().to_string()).collect()
}

fn close(actual: &[f64], expected: &[f64], name: &str) {
    assert!(actual.iter().zip(expected).all(|(left, right)| (left - right).abs() < 1e-9), "{name}: {actual:?} != {expected:?}");
}

fn block(fixture: &Value) -> Block3dSnapshot {
    let mut snapshot = Block3dSnapshot::default();
    snapshot.vortices = from_json_str(&fixture.get("vortices").unwrap().to_string(), JsonMemberPolicy::Reject).unwrap();
    semio_s_artifact_block_3d_model::set_vortex_kinds(&mut snapshot, &[Block3dVortexKind { id: "a".into(), name: "a".into(), label: "A".into(), color: "#000000".into(), default_cable_kind: "cable.link".into() }]);
    snapshot
}

fn applied(snapshot: &Block3dSnapshot, mutations: &[Block3dMutation]) -> Block3dSnapshot {
    mutations.iter().fold(snapshot.clone(), |base, mutation| protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).unwrap())
}

#[test]
fn turns_and_drops_match_the_fixture() {
    let fixture = fixture();
    let snapshot = block(&fixture);
    for case in rows(&fixture, "edits") {
        let name = text(case, "name");
        let ids = strings(case, "ids");
        let mutations = if text(case, "operation") == "rotate" {
            rotate_mutations(&snapshot, &ids, triple(case, "axis"), case.get("angle").and_then(Value::as_f64).unwrap())
        } else {
            drop_mutations(&snapshot, &ids[0], triple(case, "position"), triple(case, "normal"))
        };
        for (vortex, row) in applied(&snapshot, &mutations).vortices.iter().zip(rows(case, "expected")) {
            close(&[vortex.position, vortex.direction].concat(), &[triple(row, "position"), triple(row, "direction")].concat(), &name);
        }
    }
}

#[test]
fn camera_poses_match_the_fixture() {
    let fixture = fixture();
    let snapshot = block(&fixture);
    let camera = fixture.get("camera").unwrap();
    let current = BlockCamera3d { position: triple(camera, "position"), target: triple(camera, "target"), zoom: 1.0 };
    for case in rows(&fixture, "focus") {
        let name = text(case, "name");
        match (focus_camera(&snapshot, &strings(case, "ids"), &current), case.get("expected").filter(|expected| expected.get("position").is_some())) {
            (Some(actual), Some(expected)) => close(&[actual.position, actual.target].concat(), &[triple(expected, "position"), triple(expected, "target")].concat(), &name),
            (actual, expected) => assert!(actual.is_none() && expected.is_none(), "{name}"),
        }
    }
    for case in rows(&fixture, "views") {
        let actual = standard_camera(&current, &text(case, "view")).unwrap();
        close(&actual.position, &triple(case, "expected"), &text(case, "view"));
        assert_eq!(actual.target, current.target);
    }
    assert!(standard_camera(&current, "sideways").is_none());
}

#[test]
fn metadata_lines_add_replace_remove_and_refuse() {
    let fixture = fixture();
    let metadata = fixture.get("metadata").unwrap();
    let mut snapshot = Block3dSnapshot::default();
    let representation = metadata.get("representation").unwrap();
    snapshot.representations.push(BlockRepresentation { id: text(representation, "id"), name: text(representation, "name"), mesh_url: None, tags: strings(representation, "tags"), lod: None, description: String::new(), attributes: Vec::new() });
    snapshot.authors = from_json_str::<Vec<BlockAuthor>>(&metadata.get("authors").unwrap().to_string(), JsonMemberPolicy::Reject).unwrap();
    snapshot.attributes = from_json_str::<Vec<BlockAttribute>>(&metadata.get("attributes").unwrap().to_string(), JsonMemberPolicy::Reject).unwrap();
    snapshot.compatibility = from_json_str::<Vec<BlockCompatibilityRule>>(&metadata.get("compatibility").unwrap().to_string(), JsonMemberPolicy::Reject).unwrap();
    snapshot.meta.description = text(metadata, "description");
    for case in rows(&fixture, "metadataCases") {
        let name = text(case, "name");
        let mutations = metadata_mutations(&snapshot, &text(case, "field"), &text(case, "id"), &text(case, "key"), &text(case, "value"));
        assert_eq!(mutations.is_none(), case.get("refused").and_then(Value::as_bool).unwrap(), "{name}");
        let result = applied(&snapshot, &mutations.unwrap_or_default());
        let expected = case.get("expected").unwrap();
        assert_eq!(result.representations[0].tags, strings(expected, "tags"), "{name}");
        assert_eq!(result.authors.iter().map(author_line).collect::<Vec<_>>(), strings(expected, "authors"), "{name}");
        assert_eq!(result.attributes.iter().map(attribute_line).collect::<Vec<_>>(), strings(expected, "attributes"), "{name}");
        assert_eq!(result.compatibility.iter().map(rule_line).collect::<Vec<_>>(), strings(expected, "rules"), "{name}");
        assert_eq!(result.meta.description, text(expected, "description"), "{name}");
    }
}
