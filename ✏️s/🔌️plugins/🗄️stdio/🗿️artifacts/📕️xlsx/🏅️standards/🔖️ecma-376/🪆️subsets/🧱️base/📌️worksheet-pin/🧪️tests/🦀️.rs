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
            let workbook = XlsxWorkbook { date_1904: false, sheets: index.iter().map(|(_, name)| XlsxSheet { name: name.clone(), cells: Vec::new() }).collect(), shared_strings: Vec::new() };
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

fn lifecycle_index(names: &[String]) -> Vec<(String, String)> {
    names.iter().enumerate().map(|(position, name)| (format!("rId{}", position + 1), name.clone())).collect()
}

fn lifecycle_names(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect()
}

fn lifecycle_stem(locale: &str) -> &'static str {
    use crate::lifecycle::lifecycle_labels;
    use semio_ui_locale::Locale;
    lifecycle_labels(if locale == "de" { Locale::De } else { Locale::En }).default_name.as_str()
}

#[test]
fn navigator_rows_plan_moves_removal_and_default_names_from_the_fixture() {
    use crate::lifecycle::{default_name, plan};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔁️lifecycle.json")).unwrap();
    for case in fixture["plans"].as_array().unwrap() {
        let index = lifecycle_index(&lifecycle_names(&case["sheets"]));
        let rows = plan(&index);
        let expected = case["rows"].as_array().unwrap();
        assert_eq!(rows.len(), expected.len(), "{}", case["name"]);
        for (row, expected) in rows.iter().zip(expected) {
            assert_eq!(row.name, expected["name"].as_str().unwrap(), "{}", case["name"]);
            assert_eq!(row.move_up.map(u64::from), expected["moveUp"].as_u64(), "{} {}", case["name"], row.name);
            assert_eq!(row.move_down.map(u64::from), expected["moveDown"].as_u64(), "{} {}", case["name"], row.name);
            assert_eq!(row.remove, expected["remove"].as_bool().unwrap(), "{} {}", case["name"], row.name);
        }
        assert_eq!(default_name(&index, lifecycle_stem(case["locale"].as_str().unwrap())), case["addName"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn navigator_bindings_replay_the_fixture_sequences_in_the_order_calamine_reads() {
    use crate::lifecycle::{default_name, plan};
    use calamine::Reader;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔁️lifecycle.json")).unwrap();
    for sequence in fixture["sequences"].as_array().unwrap() {
        let mut names = lifecycle_names(&sequence["initial"]);
        for step in sequence["steps"].as_array().unwrap() {
            let index = lifecycle_index(&names);
            let rows = plan(&index);
            let (args, control) = (&step["args"], step["via"]["control"].as_str().unwrap());
            let row = step["via"]["row"].as_str().map(|name| rows.iter().find(|row| row.name == name).unwrap_or_else(|| panic!("{} has no row {name}", sequence["name"])));
            match (control, step["command"].as_str().unwrap(), row) {
                ("rename", "rename-worksheet", Some(row)) => {
                    assert_eq!(args["name"].as_str().unwrap(), row.name);
                    let position = names.iter().position(|name| *name == row.name).unwrap();
                    names[position] = args["value"].as_str().unwrap().to_string();
                }
                ("moveUp" | "moveDown", "move-worksheet", Some(row)) => {
                    let destination = if control == "moveUp" { row.move_up } else { row.move_down }.expect("the row offers this move");
                    assert_eq!((args["name"].as_str().unwrap(), args["position"].as_u64().unwrap()), (row.name.as_str(), u64::from(destination)));
                    let from = names.iter().position(|name| *name == row.name).unwrap();
                    let moved = names.remove(from);
                    names.insert(destination as usize - 1, moved);
                }
                ("remove", "remove-worksheet", Some(row)) => {
                    assert!(row.remove);
                    assert_eq!(args["name"].as_str().unwrap(), row.name);
                    names.retain(|name| *name != row.name);
                }
                ("add", "add-worksheet", None) => {
                    assert_eq!(args["name"].as_str().unwrap(), default_name(&index, lifecycle_stem(sequence["locale"].as_str().unwrap())));
                    names.push(args["name"].as_str().unwrap().to_string());
                }
                other => panic!("unknown step {other:?}"),
            }
            assert_eq!(names, lifecycle_names(&step["after"]), "{} {}", sequence["name"], step["command"]);
        }
        let workbook = XlsxWorkbook { date_1904: false, sheets: names.iter().map(|name| XlsxSheet { name: name.clone(), cells: Vec::new() }).collect(), shared_strings: Vec::new() };
        let bytes = encode_xlsx(&build_minimal_xlsx(workbook)).unwrap();
        let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(reference.sheet_names(), names, "{}", sequence["name"]);
    }
}

#[test]
fn lifecycle_labels_exist_in_english_and_german_without_a_default_language() {
    use crate::lifecycle::lifecycle_labels;
    use semio_ui_locale::Locale;
    let (english, german) = (lifecycle_labels(Locale::En), lifecycle_labels(Locale::De));
    let mut count = 0;
    english.for_each_label(|name, label| {
        count += 1;
        let mut other = None;
        german.for_each_label(|german_name, german_label| if german_name == name { other = Some(german_label.as_str().to_string()) });
        assert!(!label.as_str().is_empty() && other.is_some_and(|text| !text.is_empty() && text != label.as_str()), "{name}");
    });
    assert_eq!(count, 7);
}
