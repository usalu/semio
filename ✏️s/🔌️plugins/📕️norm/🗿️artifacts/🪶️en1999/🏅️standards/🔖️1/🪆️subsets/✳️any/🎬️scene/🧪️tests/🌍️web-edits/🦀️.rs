//! 🌍️ The edits a visitor of the web page makes in the example it opens, with the numbers of the report before and after each. The Python oracle recomputes the same table. See [`super`].

use super::*;
use super::unit::filed;
use serde_json::Value;

const EDITED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🧪️tests/🧫️fixtures/🌍️web-edits/🔣️.json");

/// 🧫️ The table of the edits and the document each of them leaves.
fn edited() -> Vec<(Value, En1999Snapshot)> {
    let table: Value = serde_json::from_slice(&std::fs::read(EDITED).expect("the table of the edits")).expect("the table decodes");
    let example = std::path::Path::new(EDITED).parent().expect("a folder").join(table["document"].as_str().expect("a document"));
    let opened: Value = serde_json::from_slice(&std::fs::read(example).expect("the example")).expect("the example decodes");
    table["edits"].as_array().expect("edits").iter().map(|edit| {
        let mut document = opened.clone();
        for change in edit["changes"].as_array().expect("changes") {
            let rows = document[change["collection"].as_str().expect("a collection")].as_array_mut().expect("rows");
            let row = rows.iter_mut().find(|row| row["id"] == change["id"]).expect("the edited row");
            let field = row.get_mut(change["field"].as_str().expect("a field")).expect("the edited field");
            *field = change["value"].clone();
        }
        (edit.clone(), serde_json::from_value(document).expect("the edited document decodes"))
    }).collect()
}

#[test]
fn the_edits_of_the_web_page_give_the_neutral_numbers() {
    let mut wrong = Vec::new();
    for (edit, document) in edited() {
        let report = filed(&document);
        for (id, expected) in edit["utilisation"].as_object().expect("rows") {
            let found = report.checks.iter().find(|check| check.id == *id).unwrap_or_else(|| panic!("{}: no row {id}", edit["name"]));
            if (found.utilization - expected.as_f64().expect("a number")).abs() > 5.0e-4 {
                wrong.push(format!("{} {id}: {:.4} instead of {expected}", edit["name"], found.utilization));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_oracle_confirms_the_edits_of_the_web_page() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🔮️oracles/⚖️compliance/🐍️.py");
    let output = norm::python_oracle::run_ok(script, &["--web-edits".as_ref(), EDITED.as_ref()], None);
    let answer: Value = serde_json::from_slice(&output.stdout).expect("the answer decodes");
    assert_eq!(answer["failures"], serde_json::json!([]));
}
