use super::*;
use serde_json::Value;

fn triple(value: &Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("fixture number"))
}

fn placed_box(kernel: &mut Brep, spec: &Value) -> GeometryHandle {
    let [w, d, h] = triple(&spec["size"]);
    let solid = kernel.box_prim_sync(w, d, h).unwrap();
    kernel.translate_sync(&solid, triple(&spec["translate"])).unwrap()
}

/// 🧪️ A compound goes through every transform as a compound of the same members, and through every boolean as their union,
/// with the volumes of the language-agnostic `compound-operands` fixture.
#[test]
fn compounds_are_transformed_and_booleaned() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/compound-operands/🔣️.json")).unwrap();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    let mut kernel = Brep::new();
    let members: Vec<GeometryHandle> = fixture["members"].as_array().unwrap().iter().map(|spec| placed_box(&mut kernel, spec)).collect();
    let compound = kernel.compound_sync(&members).unwrap();
    for case in fixture["transforms"].as_array().unwrap() {
        let out = match case["id"].as_str().unwrap() {
            "translate" => kernel.translate_sync(&compound, triple(&case["offset"])),
            "mirror" => kernel.mirror_sync(&compound, triple(&case["origin"]), triple(&case["normal"])),
            "scale" => kernel.scale_sync(&compound, case["factor"].as_f64().unwrap(), [0.0; 3]),
            _ => kernel.copy_shape_sync(&compound),
        }
        .unwrap_or_else(|error| panic!("{case}: {error}"));
        assert_eq!(kernel.explode_sync(&out).unwrap().len(), members.len(), "{case}");
        let volume = kernel.volume_sync(&out).unwrap();
        assert!((volume - case["volume"].as_f64().unwrap()).abs() <= tolerance, "{case}: {volume}");
    }
    for case in fixture["booleans"].as_array().unwrap() {
        let tool = placed_box(&mut kernel, &case["tool"]);
        let out = match case["operation"].as_str().unwrap() {
            "cut" => kernel.cut_sync(&compound, &tool),
            "intersect" => kernel.intersect_sync(&compound, &tool),
            _ => kernel.fuse_sync(&compound, &tool),
        }
        .unwrap_or_else(|error| panic!("{case}: {error}"));
        let volume = kernel.volume_sync(&out).unwrap();
        assert!((volume - case["volume"].as_f64().unwrap()).abs() <= tolerance, "{case}: {volume}");
    }
}
