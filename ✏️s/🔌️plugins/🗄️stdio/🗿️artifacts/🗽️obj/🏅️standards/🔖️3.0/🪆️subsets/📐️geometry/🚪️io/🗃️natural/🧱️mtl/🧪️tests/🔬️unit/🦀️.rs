use super::*;
use crate::natural_file::{decode_obj, encode_obj};

const FIXTURE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧱️material-library/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture is JSON")
}

fn expected() -> ObjMaterialLibrary {
    let fixture = fixture();
    let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    ObjMaterialLibrary {
        preamble: strings(&fixture["preamble"]),
        materials: fixture["materials"].as_array().unwrap().iter().map(|material| ObjMaterial {
            name: material["name"].as_str().unwrap().to_owned(),
            diffuse: material["diffuse"].as_array().map(|values| std::array::from_fn(|index| values[index].as_f64().unwrap())),
            dissolve: material["dissolve"].as_f64(),
            diffuse_map: material["map"].as_object().map(|map| ObjTextureMap { options: strings(&map["options"]), path: map["path"].as_str().unwrap().to_owned() }),
            roughness: material["roughness"].as_f64(),
            metallic: material["metallic"].as_f64(),
            unknown: strings(&material["unknown"]),
        }).collect(),
    }
}

#[test]
fn a_material_library_is_read_and_round_trips() {
    let library = parse_mtl(fixture()["mtl"].as_str().unwrap()).unwrap();
    assert_eq!(library, expected());
    assert_eq!(parse_mtl(&write_mtl(&library)).unwrap(), library);
}

#[test]
fn malformed_statements_are_refused_with_their_line() {
    for text in fixture()["refused"].as_array().unwrap() {
        let error = parse_mtl(text.as_str().unwrap()).unwrap_err();
        assert!(error.starts_with("mtl line "), "{error}");
    }
}

#[test]
fn faces_carry_the_active_material_through_a_round_trip() {
    let fixture = fixture();
    let snapshot = decode_obj(fixture["obj"].as_str().unwrap()).unwrap();
    let expected: Vec<Option<&str>> = fixture["faceMaterials"].as_array().unwrap().iter().map(serde_json::Value::as_str).collect();
    assert_eq!(face_materials(&snapshot), expected);
    assert_eq!(face_materials(&decode_obj(&encode_obj(&snapshot).unwrap()).unwrap()), expected);
}

#[test]
fn a_third_party_reader_agrees_on_the_library_and_the_assignment() {
    let fixture = fixture();
    let written = write_mtl(&parse_mtl(fixture["mtl"].as_str().unwrap()).unwrap());
    let (models, materials) = tobj::load_obj_buf(&mut fixture["obj"].as_str().unwrap().as_bytes(), &tobj::LoadOptions::default(), |_| tobj::load_mtl_buf(&mut written.as_bytes())).unwrap();
    let materials = materials.unwrap();
    let ours = expected();
    assert_eq!(materials.len(), ours.materials.len());
    for (theirs, ours) in materials.iter().zip(&ours.materials) {
        assert_eq!(theirs.name, ours.name);
        assert_eq!(theirs.diffuse.map(|value| value.map(f64::from)), ours.diffuse);
        if let Some(dissolve) = ours.dissolve.filter(|_| theirs.dissolve.is_some()) {
            assert_eq!(theirs.dissolve.map(f64::from), Some(dissolve));
        }
        assert_eq!(theirs.unknown_param.get("Pr").map(|value| value.parse::<f64>().unwrap()), ours.roughness);
        assert_eq!(theirs.unknown_param.get("Pm").map(|value| value.parse::<f64>().unwrap()), ours.metallic);
        assert_eq!(theirs.diffuse_texture.as_ref().map(|path| path.ends_with("a b.png")), ours.diffuse_map.as_ref().map(|_| true));
    }
    let assigned: Vec<Option<&str>> = models.iter().flat_map(|model| std::iter::repeat_n(model.mesh.material_id.map(|index| materials[index].name.as_str()), model.mesh.indices.len() / 3)).collect();
    let decoded = decode_obj(fixture["obj"].as_str().unwrap()).unwrap();
    assert_eq!(assigned, face_materials(&decoded));
}
