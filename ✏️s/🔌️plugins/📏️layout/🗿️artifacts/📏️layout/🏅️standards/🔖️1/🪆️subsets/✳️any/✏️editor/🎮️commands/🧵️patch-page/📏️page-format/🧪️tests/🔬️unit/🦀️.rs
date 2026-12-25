use super::*;

fn pair(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
}

#[test]
fn formats_and_orientations_follow_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let formats = fixture["formats"].as_array().unwrap();
    assert_eq!(formats.len(), PAGE_FORMATS.len());
    for (row, format) in formats.iter().zip(&PAGE_FORMATS) {
        assert_eq!((row["id"].as_str().unwrap(), pair(&row["size"])), (format.id, format.points()));
        let (sides, per_inch) = if row["millimetres"].is_array() { (pair(&row["millimetres"]), MILLIMETRES_PER_INCH) } else { (pair(&row["inches"]), 1.0) };
        assert_eq!(sides.map(|side| (side / per_inch * POINTS_PER_INCH).round()), format.points(), "published size of {}", format.id);
        if let Some(name) = row["name"].as_str() {
            assert!(name.contains(&format!("{}x{}", sides[0], sides[1])), "{name}");
        }
        if row["emu"].is_array() {
            assert_eq!(pair(&row["emu"]).map(|emu| (emu / 914_400.0 * POINTS_PER_INCH).round()), format.points());
        }
    }
    for case in fixture["detect"].as_array().unwrap() {
        let [width, height] = pair(&case["size"]);
        assert_eq!((format_of(width, height), orientation_of(width, height)), (case["format"].as_str().unwrap(), case["orientation"].as_str().unwrap()), "{case}");
    }
    let mut page = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document().pages.remove(0);
    for case in fixture["writes"].as_array().unwrap() {
        [page.width, page.height] = pair(&case["from"]);
        let (field, value) = (case["field"].as_str().unwrap(), case["value"].as_str().unwrap());
        let written = mutations(&page, field, value);
        if case["to"].is_null() {
            assert!(written.is_err(), "{case}");
            continue;
        }
        let written = written.unwrap();
        assert_eq!(written.len() as u64, case["mutations"].as_u64().unwrap(), "{case}");
        let mut size = [page.width, page.height];
        for mutation in &written {
            match mutation {
                LayoutMutation::ChangePageWidth(leaf) => size[0] = leaf.new_width,
                LayoutMutation::ChangePageHeight(leaf) => size[1] = leaf.new_height,
                other => panic!("unexpected {other:?}"),
            }
        }
        assert_eq!(size, pair(&case["to"]), "{case}");
    }
}
