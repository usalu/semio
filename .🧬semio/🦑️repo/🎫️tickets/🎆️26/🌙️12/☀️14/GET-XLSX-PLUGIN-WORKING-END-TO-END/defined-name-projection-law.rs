#[test]
fn defined_name_literal_reference_projects_only_bounded_qualified_rectangles() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{qualified_defined_name_reference, MAX_DEFINED_NAME_REFERENCE_CELLS};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("defined-name-navigation.json")).unwrap();
    assert_eq!(MAX_DEFINED_NAME_REFERENCE_CELLS, fixture["maxCells"].as_u64().unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let reference = qualified_defined_name_reference(case["expression"].as_str().unwrap());
        if case["projection"] == "none" { assert!(reference.is_none(), "{}", case["name"]); continue; }
        let reference = reference.unwrap_or_else(|| panic!("{} should be a literal", case["name"]));
        let bounds = case["literalBounds"].as_array().unwrap();
        assert_eq!(reference.sheet_name, case["literalSheet"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!([u64::from(reference.first_row), u64::from(reference.first_column) + 1, u64::from(reference.last_row), u64::from(reference.last_column) + 1], std::array::from_fn(|index| bounds[index].as_u64().unwrap()), "{}", case["name"]);
    }
    assert!(qualified_defined_name_reference(&"x".repeat(4097)).is_none());
    assert!(qualified_defined_name_reference("'Data'!$A$1:'Budget'!$B$2").is_none());
    assert!(qualified_defined_name_reference("'Data'!$A$1#").is_none());
}
