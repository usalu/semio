use super::DrawingExtent;

#[test]
fn drawing_frame_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut extent = DrawingExtent::default();
        for point in row["points"].as_array().unwrap() {
            extent.include([point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).unwrap();
        }
        match extent.frame() {
            Ok(frame) => {
                assert_eq!(frame.canvas, serde_json::from_value::<[f64; 2]>(row["canvas"].clone()).unwrap(), "{}", row["name"]);
                assert_eq!(frame.translation, serde_json::from_value::<[f64; 2]>(row["translation"].clone()).unwrap(), "{}", row["name"]);
            }
            Err(_) => {
                assert!(row["canvas"].is_null(), "{}", row["name"]);
                assert!(row["translation"].is_null(), "{}", row["name"]);
            }
        }
    }
    let mut extent = DrawingExtent::default();
    assert!(extent.include([f64::NAN, 1.0]).is_err());
    assert!(extent.include([0.0, f64::INFINITY]).is_err());
    assert!(extent.frame().is_err());
}
