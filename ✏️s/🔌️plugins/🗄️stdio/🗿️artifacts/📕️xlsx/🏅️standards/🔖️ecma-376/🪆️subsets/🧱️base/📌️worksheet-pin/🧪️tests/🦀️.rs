//! 🧪️ Per-window worksheet choice against the workbook order fixture.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;

#[test]
fn each_grid_resolves_its_pin_before_the_shared_navigator() {
    use calamine::Reader;
    use crate::{resolve, WorksheetPin};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let index: Vec<(String, String)> = case["index"].as_array().unwrap().iter().map(|sheet| (sheet[0].as_str().unwrap().into(), sheet[1].as_str().unwrap().into())).collect();
        let pin = WorksheetPin { relationship_id: case["pin"].as_str().map(str::to_string) };
        let result = resolve(&index, Some(&pin), case["navigator"].as_str());
        assert_eq!(result.map(|position| index[position].0.as_str()), case["expected"].as_str(), "{}", case["name"]);
        assert_eq!(resolve(&index, None, case["navigator"].as_str()), resolve(&index, Some(&WorksheetPin::default()), case["navigator"].as_str()));
        if let Some(position) = result {
            let workbook = XlsxWorkbook { sheets: index.iter().map(|(_, name)| XlsxSheet { name: name.clone(), cells: Vec::new() }).collect(), shared_strings: Vec::new() };
            let bytes = encode_xlsx(&build_minimal_xlsx(workbook)).unwrap();
            let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            assert_eq!(reference.sheet_names()[position], index[position].1, "{}", case["name"]);
        }
    }
    let index = vec![("rId1".into(), "First".into()), ("rId2".into(), "Second".into())];
    let first = WorksheetPin { relationship_id: Some("rId1".into()) };
    let second = WorksheetPin { relationship_id: Some("rId2".into()) };
    assert_eq!((resolve(&index, Some(&first), Some("rId2")), resolve(&index, Some(&second), Some("rId1"))), (Some(0), Some(1)));
}
