use super::*;

#[test]
fn row_utf8_budget_matches_neutral_vectors() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("catalogue-budget.json")).unwrap();
    for row in rows {
        let fields = row["fields"].as_array().unwrap().iter().map(|field| (field["text"].as_str().unwrap(), field["max"].as_u64().unwrap() as usize)).collect::<Vec<_>>();
        let result = row_total(&fields, row["prior"].as_u64().unwrap() as usize, row["limit"].as_u64().unwrap() as usize);
        assert_eq!(result.is_some(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(result, row["total"].as_u64().map(|value| value as usize));
    }
}

#[test]
fn nested_static_identifiers_follow_the_same_utf8_budget() {
    let mut snapshot = Iso16757Snapshot::default();
    let product = &mut snapshot.catalogue.products[0];
    let mut value = product.variants[0].property_values[0].clone();
    value.definition_id = "ä".repeat(511);
    product.static_properties.push(value);
    let fields = nested_row(&snapshot.catalogue, 0, 0).unwrap();
    assert!(row_total(&fields, 0, 4096).is_none());
    assert!(nested_row(&snapshot.catalogue, 0, 1).is_none());
}
