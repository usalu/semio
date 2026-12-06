use super::*;
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::parse_geometry;

fn fixture() -> DslValue {
    let root = semio_framework_pack_json::parse(include_str!("../../../../../🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    semio_framework_pack_json::to_dsl_value(&root)
}

fn strings(value: Option<&DslValue>) -> Vec<String> {
    value.and_then(DslValue::as_array).unwrap_or_default().iter().filter_map(|entry| entry.as_str().map(str::to_string)).collect()
}

fn triple(value: &DslValue) -> [f64; 3] {
    let parts = value.as_array().expect("vec3");
    [0, 1, 2].map(|index| parts[index].as_f64().expect("number"))
}

fn walls(fixture: &DslValue) -> Vec<(String, String)> {
    fixture.get("transfer").and_then(|transfer| transfer.get("objects")).and_then(DslValue::as_array).expect("objects").iter().map(|object| (object.get("id").and_then(DslValue::as_str).expect("id").to_string(), object.get("face").and_then(DslValue::as_str).expect("face").to_string())).collect()
}

fn models_for(fixture: &DslValue, case: &DslValue) -> Vec<CadLinkedModel> {
    let shape = parse_geometry(fixture.get("shape"));
    let transfer = fixture.get("transfer").expect("transfer");
    let prefix = transfer.get("idPrefix").and_then(DslValue::as_str).expect("prefix");
    let faces: Vec<String> = walls(fixture).into_iter().map(|(_, face)| face).collect();
    let mut energy = transfer_primitives(&shape, &faces, prefix);
    if let Some(extra) = case.get("extras").and_then(|extras| extras.get("energy")) {
        let extra = parse_geometry(Some(extra));
        energy.vertices.extend(extra.vertices);
        energy.edges.extend(extra.edges);
        energy.wires.extend(extra.wires);
        energy.faces.extend(extra.faces);
    }
    vec![CadLinkedModel { id: "shape".into(), geometry: shape }, CadLinkedModel { id: "energy".into(), geometry: energy }]
}

fn run_case(fixture: &DslValue, case: &DslValue) {
    let name = case.get("id").and_then(DslValue::as_str).expect("case id");
    let mut models = models_for(fixture, case);
    let before: Vec<CadPrimitiveHashes> = models.iter().map(|model| primitive_hashes(&model.geometry)).collect();
    let moves = case.get("edit").and_then(|edit| edit.get("moves")).and_then(DslValue::as_array).expect("moves");
    let edit = CadGeometryEdit::TranslatePrimitives { moves: moves.iter().map(|entry| CadPrimitiveMove { primitive_id: entry.get("primitiveId").and_then(DslValue::as_str).expect("primitive").to_string(), delta: triple(entry.get("delta").expect("delta")) }).collect() };
    let origin = case.get("origin").and_then(DslValue::as_str).expect("origin");
    let outcome = apply_linked_edit(&mut models, origin, &edit).expect(name);
    let expect = case.get("expect").expect("expect");
    let prefix = fixture.get("transfer").and_then(|transfer| transfer.get("idPrefix")).and_then(DslValue::as_str).expect("prefix");
    for (model_id, ids) in expect.get("edited").and_then(DslValue::as_object).expect("edited") {
        let mut actual: Vec<String> = outcome.edited.iter().filter(|primitive| &primitive.model_id == model_id).map(|primitive| primitive.primitive_id.clone()).collect();
        actual.sort();
        let mut wanted = strings(Some(ids));
        wanted.sort();
        assert_eq!(actual, wanted, "{name}: edited in {model_id}");
    }
    for (model_id, positions) in expect.get("positions").and_then(DslValue::as_object).expect("positions") {
        let model = models.iter().find(|model| &model.id == model_id).expect("model");
        for (vertex_id, position) in positions.as_object().expect("vertices") {
            let actual = model.geometry.vertices.iter().find(|vertex| &vertex.id == vertex_id).expect("vertex").position;
            let wanted = triple(position);
            assert!((0..3).all(|axis| (actual[axis] - wanted[axis]).abs() < 1e-9), "{name}: {model_id}/{vertex_id} {actual:?} != {wanted:?}");
        }
    }
    let after: Vec<CadPrimitiveHashes> = models.iter().map(|model| primitive_hashes(&model.geometry)).collect();
    let energy = models.iter().position(|model| model.id == "energy").expect("energy");
    let shape = models.iter().position(|model| model.id == "shape").expect("shape");
    let wall_faces: BTreeMap<String, String> = walls(fixture).into_iter().collect();
    let changed = |wall: &str| before[energy].faces[&format!("{prefix}{}", wall_faces[wall])] != after[energy].faces[&format!("{prefix}{}", wall_faces[wall])];
    for wall in strings(expect.get("changedWalls")) {
        assert!(changed(&wall), "{name}: {wall} must move");
    }
    for wall in strings(expect.get("unchangedWalls")) {
        assert!(!changed(&wall), "{name}: {wall} must stay");
    }
    let wanted_warnings = expect.get("warnings").and_then(DslValue::as_array).expect("warnings");
    assert_eq!(outcome.warnings.len(), wanted_warnings.len(), "{name}: warnings {:?}", outcome.warnings);
    for (warning, wanted) in outcome.warnings.iter().zip(wanted_warnings) {
        assert_eq!(warning.code, wanted.get("code").and_then(DslValue::as_str).expect("code"));
        assert_eq!(warning.model_id, wanted.get("model").and_then(DslValue::as_str).expect("model"));
        assert_eq!(warning.origin_model_id, wanted.get("origin").and_then(DslValue::as_str).expect("origin"));
        let (mut actual, mut ids) = (warning.primitive_ids.clone(), strings(wanted.get("primitiveIds")));
        actual.sort();
        ids.sort();
        assert_eq!(actual, ids, "{name}: unlinked primitives");
    }
    if wanted_warnings.is_empty() {
        for (_, face) in walls(fixture) {
            assert_eq!(after[shape].faces[&face], after[energy].faces[&format!("{prefix}{face}")], "{name}: {face} stays linked");
        }
    }
}

#[test]
fn language_agnostic_linked_editing_cases_hold() {
    let fixture = fixture();
    for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
        run_case(&fixture, case);
    }
}

#[test]
fn an_unknown_primitive_or_model_is_an_error() {
    let fixture = fixture();
    let mut models = models_for(&fixture, &fixture.get("cases").and_then(DslValue::as_array).expect("cases")[0]);
    let edit = CadGeometryEdit::TranslatePrimitives { moves: vec![CadPrimitiveMove { primitive_id: "nope".into(), delta: [1.0, 0.0, 0.0] }] };
    assert_eq!(apply_linked_edit(&mut models, "shape", &edit), Err(CadLinkedEditError::UnknownPrimitive("nope".into())));
    assert_eq!(apply_linked_edit(&mut models, "ghost", &edit), Err(CadLinkedEditError::UnknownModel("ghost".into())));
}

#[test]
fn a_model_without_shared_primitives_is_never_warned() {
    let fixture = fixture();
    let mut models = models_for(&fixture, &fixture.get("cases").and_then(DslValue::as_array).expect("cases")[0]);
    models.push(CadLinkedModel { id: "stranger".into(), geometry: CadGeometry::default() });
    let edit = CadGeometryEdit::TranslatePrimitives { moves: vec![CadPrimitiveMove { primitive_id: "ev1".into(), delta: [1.0, 0.0, 0.0] }] };
    assert!(apply_linked_edit(&mut models, "shape", &edit).expect("edit").warnings.is_empty());
}
