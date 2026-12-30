//! ➖️ Extreme numbers: no entry gives a row with a negative or endless utilisation. See [`super`].

use super::*;
use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_artifact_norm_din4108_inferences::Din4108Units;
use semio_s_artifact_norm_din4108_model::CaseRow;
use semio_s_plugin_norm_compliance::design_case::{entry, CaseCatalogue};
use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 📐️ The values a number is tried with; a zero becomes one above and one below.
fn trials(value: f64) -> Vec<f64> {
    if value == 0.0 { vec![-1.0, 1.0] } else { [-10.0, -1.0, 0.0, 1e4, 0.1, 1e-4].iter().map(|factor| value * factor).collect() }
}

/// 📚️ A document with one design case for every row of the registry fixture.
fn every_case() -> Din4108Snapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inferences/⚖️checks/🧪️tests/📎️registry-rows/🔣️.json")).expect("the registry fixture");
    let cases = fixture["cases"].as_array().expect("cases").iter().enumerate().map(|(index, row)| {
        let entry = entry::<Din4108Cases>(row["entry"].as_str().expect("entry")).expect("a catalogue entry");
        let mut case = Din4108Cases::new_document_case(&entry, &format!("case-{index}"));
        for (key, value) in row["values"].as_object().expect("values") {
            if let Some(number) = value.as_f64() {
                case.values.numbers.insert(key.clone(), number);
            } else {
                case.values.texts.insert(key.clone(), value.as_str().expect("a text").into());
            }
        }
        CaseRow::from(&case)
    });
    Din4108Snapshot { cases: cases.collect(), ..Din4108Snapshot::default() }
}

#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let (mut tried, mut found) = (0, Vec::new());
    for document in [Din4108Snapshot::compliant_etics_dwelling().with_timber_frame_wall(), Din4108Snapshot::failing_thin_insulation(), every_case()] {
        let tree = serde_json::to_value(&document).expect("JSON");
        let units = Din4108Units::units(&document);
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            let path = at[1..].replace('/', ".");
            for trial in trials(value) {
                let mut changed = tree.clone();
                *changed.pointer_mut(&at).expect("the number") = serde_json::json!(trial);
                let changed: Din4108Snapshot = serde_json::from_value(changed).expect("the edited document");
                tried += 1;
                let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !check.utilization.is_finite() || check.utilization < 0.0 || check.stations.iter().any(|station| !station.is_well_formed())).map(|check| format!("{path} = {trial}: {} {} {:?}", check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 1000, "{tried} documents");
    assert!(found.is_empty(), "{} rows in {tried} documents:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
