use super::same_visible_path;

#[test]
fn original_dos_and_unc_lease_spelling_is_exact() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in corpus["paths"].as_array().unwrap() {
        assert_eq!(same_visible_path(row["expected"].as_str().unwrap(),row["physical"].as_str().unwrap()),
            row["matched"].as_bool().unwrap(),"{row}");
    }
}
