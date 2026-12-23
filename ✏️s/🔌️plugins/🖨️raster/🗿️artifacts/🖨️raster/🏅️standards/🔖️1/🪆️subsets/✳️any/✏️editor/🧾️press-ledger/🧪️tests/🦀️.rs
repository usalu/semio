use super::{PressDispatch, PressLedger};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_else(|| panic!("`{key}` in {row}"))
}

fn instance(row: &Value) -> u32 {
    row["instance"].as_u64().unwrap() as u32
}

/// 🧫️ Replays the language-neutral cases the TypeScript twin replays too.
#[test]
fn every_case_publishes_the_fixture_presses() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = text(case, "name");
        let mut ledger = PressLedger::default();
        let mut history = BTreeMap::<String, bool>::new();
        let mut ended = BTreeSet::<u64>::new();
        for (at, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let (verb, row) = step.as_object().unwrap().iter().next().unwrap();
            match verb.as_str() {
                "admit" => {
                    let watch = ledger.admit(instance(row), text(row, "window"), text(row, "layer"), text(row, "press"), row["operation"].as_u64(), |operation| ended.contains(&operation));
                    assert_eq!(watch, row["watch"].as_bool().unwrap(), "{name}, step {at}");
                }
                "begin" => {
                    let runs = ledger.begin(instance(row), text(row, "window"), text(row, "layer"), text(row, "press"), row["operation"].as_u64().unwrap(), |operation| ended.contains(&operation), |edit| history.contains_key(edit));
                    assert_eq!(runs, row["runs"].as_bool().unwrap(), "{name}, step {at}");
                }
                "end" => {
                    ended.insert(row["operation"].as_u64().unwrap());
                }
                "record" => ledger.record(instance(row), text(row, "window"), text(row, "layer"), text(row, "press"), row["edit"].as_str()),
                "fill" => for index in 1..=row["count"].as_u64().unwrap() {
                    ledger.record(instance(row), text(row, "window"), text(row, "layer"), &format!("{}{index}", text(row, "prefix")), None);
                },
                "dispatch" => {
                    let open = row["open"].as_array().map(|open| (open[0].as_str().unwrap(), open[1].as_str().unwrap()));
                    let dispatch = PressDispatch { press: row["press"].as_str(), layer: text(row, "layer"), open, phase: row["phase"].as_str() };
                    let outcome = if row["refused"].as_bool().unwrap() { Err(()) } else { Ok(row["edit"].as_str()) };
                    ledger.settle(instance(row), text(row, "window"), dispatch, outcome);
                }
                "history" => history.extend(row.as_object().unwrap().iter().map(|(edit, shown)| (edit.clone(), shown.as_bool().unwrap()))),
                "publish" => {
                    let published = ledger.publication(instance(row), text(row, "window"), history.iter().map(|(edit, shown)| (edit.as_str(), *shown)), |operation| ended.contains(&operation));
                    let published = published.map_or(Value::Null, |presses| serde_json::from_str(&presses).unwrap());
                    assert_eq!(published, row["expect"], "{name}, step {at}");
                }
                other => panic!("unknown step {other}"),
            }
        }
    }
}

/// 📮️ A window without presses still carries the empty list, so a host never takes a first stroke for unlisted.
#[test]
fn a_render_without_presses_carries_an_empty_list() {
    let mut json = "{\"schema\":\"raster.document\"}".to_string();
    super::publish_presses(&mut json, u32::MAX, "nowhere", &semio_plugin::HistoryView::empty());
    let session = super::session_identity();
    assert!(session.len() == 16 && session.bytes().all(|digit| digit.is_ascii_hexdigit()));
    assert_eq!(json, format!("{{\"schema\":\"raster.document\",\"session\":\"{session}\",\"presses\":{{}}}}"));
}
