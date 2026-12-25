use super::*;
use semio_framework_expression::Value;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleCell, ScheduleRow, ScheduleTable};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ScheduleField, ScheduleKey};
use serde_json::Value as Json;

fn cell(json: &Json) -> ScheduleCell {
    match json {
        Json::String(text) => ScheduleCell::text(text.clone()),
        Json::Number(number) => ScheduleCell::number(number.as_f64().expect("a finite number")),
        _ => ScheduleCell::Empty,
    }
}

fn row(json: &Json) -> ScheduleRow {
    let kind = match json["kind"].as_str().expect("a row kind") {
        "item" => RowKind::Item,
        "group" => RowKind::Group,
        _ => RowKind::Total,
    };
    ScheduleRow { kind, level: json["level"].as_u64().expect("a level") as u32, elements: json["elements"].as_array().expect("elements").iter().map(|id| id.as_str().expect("an id").to_string()).collect(), cells: json["cells"].as_array().expect("cells").iter().map(cell).collect() }
}

fn table(keys: &[ScheduleKey], rows: &Json) -> ScheduleTable {
    ScheduleTable { keys: keys.to_vec(), rows: rows.as_array().expect("rows").iter().map(row).collect(), items: 0 }
}

fn check(name: &str, expected: &Json, got: &CalculatedCell) {
    if expected.is_null() {
        assert_eq!(*got, CalculatedCell::Empty, "{name}");
    } else if let Some(code) = expected["error"].as_str() {
        assert!(matches!(got, CalculatedCell::Error(error) if error.code == code), "{name}: {code} expected, got {got:?}");
    } else {
        let CalculatedCell::Value(value) = got else { panic!("{name}: a value expected, got {got:?}") };
        assert_eq!(value.kind().name(), expected["kind"].as_str().expect("a kind"), "{name}");
        match value {
            Value::Text(text) => assert_eq!(text, expected["value"].as_str().expect("a text"), "{name}"),
            Value::Bool(flag) => assert_eq!(*flag, expected["value"].as_bool().expect("a flag"), "{name}"),
            other => assert!((other.magnitude().expect("a magnitude") - expected["value"].as_f64().expect("a number")).abs() < 1e-9, "{name}: {other:?}"),
        }
    }
}

#[test]
fn every_fixture_case_computes_its_cells() {
    let fixture: Json = serde_json::from_str(include_str!("../🧫️fixtures/📐️calculated/🔣️.json")).expect("the fixture parses");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("a name");
        let keys: Vec<ScheduleKey> = case["keys"].as_array().expect("keys").iter().map(|key| ScheduleKey::field(ScheduleField::from_token(key.as_str().expect("a token")).expect("a field"))).collect();
        let columns: Vec<CalculatedColumn> = case["columns"].as_array().expect("columns").iter().map(|column| CalculatedColumn { name: column["name"].as_str().expect("a name").into(), formula: column["formula"].as_str().expect("a formula").into(), total: column["total"].as_bool().expect("a flag") }).collect();
        let shown = table(&keys, &case["table"]);
        let items = if case["items"].is_null() { shown.clone() } else { table(&keys, &case["items"]) };
        let collapsed: Option<Vec<usize>> = case["collapsed"].as_array().map(|list| list.iter().map(|index| index.as_u64().expect("an index") as usize).collect());
        let got = calculate(shown, &items, collapsed.as_deref(), &columns);
        let expected = case["expected"].as_array().expect("expected rows");
        assert_eq!(got.cells.len(), expected.len(), "{name}");
        assert_eq!(got.table.rows.len(), got.cells.len(), "{name}");
        for (cells, wanted) in got.cells.iter().zip(expected) {
            let wanted = wanted.as_array().expect("a row");
            assert_eq!(cells.len(), wanted.len(), "{name}");
            for (got, wanted) in cells.iter().zip(wanted) {
                check(name, wanted, got);
            }
        }
    }
}

#[test]
fn every_error_has_an_english_and_a_german_message() {
    let columns = [CalculatedColumn { name: "a".into(), formula: "a".into(), total: false }];
    let row = ScheduleRow { kind: RowKind::Item, level: 0, elements: vec!["e".into()], cells: Vec::new() };
    let table = ScheduleTable { keys: Vec::new(), rows: vec![row], items: 1 };
    let got = calculate(table.clone(), &table, None, &columns);
    let CalculatedCell::Error(error) = &got.cells[0][0] else { panic!("a cycle") };
    assert_eq!(error.label(), semio_ui_locale::LocalizedLabel::native("Circular reference", "Zirkelbezug"));
}
