use super::*;

#[test]
fn the_supplement_receipt_matches_its_exact_parent_and_reservation() {
    let corpus: Value = serde_json::from_str(include_str!("supplement.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let mut row = corpus["base"].clone();
        for (field, value) in case["changed"].as_object().unwrap() { row[field] = value.clone(); }
        let actual = supplement_matches(&row, "worker-1234", 42, 700, "unit-growth:parent-1234");
        assert_eq!(actual, case["valid"] == true, "{}", case["name"]);
    }
}
