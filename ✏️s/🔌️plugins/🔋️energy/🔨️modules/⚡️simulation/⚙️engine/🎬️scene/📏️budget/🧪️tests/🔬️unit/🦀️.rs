use super::*;

fn building(parts: usize) -> (String, String) {
    let meshes: Vec<serde_json::Value> = (0..parts).map(|part| serde_json::json!({"id": format!("mesh \"{part}\" 1.123456789 ]}}"), "data": {"positions": [part as f64 / 3.0, -0.6274509803921569, 1e-9], "indices": [0, 1, 2]}})).collect();
    let instances: Vec<serde_json::Value> = (0..parts).map(|part| serde_json::json!({"id": part.to_string(), "meshId": format!("mesh {part}"), "scale": [1.0, 1.0, 1.0]})).collect();
    (serde_json::to_string(&meshes).unwrap(), serde_json::to_string(&instances).unwrap())
}

#[test]
fn a_scene_that_fits_is_untouched() {
    let (mut meshes, mut instances) = building(100);
    let before = (meshes.clone(), instances.clone());
    assert_eq!(fit(&mut meshes, &mut instances), 0);
    assert_eq!((meshes, instances), before);
}

#[test]
fn a_larger_scene_keeps_whole_pairs_and_counts_the_rest() {
    let (whole, _) = building(9000);
    let (mut meshes, mut instances) = building(9000);
    let left_out = fit(&mut meshes, &mut instances);
    assert!(left_out > 0 && meshes.len() + instances.len() <= SCENE_BYTES);
    let (shapes, placed): (Vec<serde_json::Value>, Vec<serde_json::Value>) = (serde_json::from_str(&meshes).unwrap(), serde_json::from_str(&instances).unwrap());
    assert_eq!((shapes.len(), placed.len()), (9000 - left_out, 9000 - left_out));
    let whole: Vec<serde_json::Value> = serde_json::from_str(&whole).unwrap();
    for (shape, original) in shapes.iter().zip(&whole) {
        assert_eq!(shape["id"], original["id"]);
        for axis in 0..3 {
            assert!((shape["data"]["positions"][axis].as_f64().unwrap() - original["data"]["positions"][axis].as_f64().unwrap()).abs() < 1e-4);
        }
    }
    assert!(notice(left_out, Locale::En).unwrap().contains(&left_out.to_string()) && notice(0, Locale::De).is_none());
}
