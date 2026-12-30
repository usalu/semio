//! 🌍️ The edits a visitor of the web page makes in the example it opens, with the utilisations before and after each; the Python oracle recomputes the same table.

use super::unit::report_of;
use super::*;
use model::En1998Snapshot;
use serde_json::Value;

const TABLE: &str = include_str!("../🧫️fixtures/🌍️web-edits/🔣️.json");

fn table() -> Value {
    serde_json::from_str(TABLE).expect("the table of the edits")
}

fn opened() -> En1998Snapshot {
    En1998Snapshot::compliant_de_office().with_example_joints(false)
}

fn edited(edit: &Value) -> En1998Snapshot {
    let mut document = opened();
    let building = &mut document.buildings[0];
    let (id, field) = match edit["id"].as_str().expect("id") {
        "stronger-ground-motion" => ("site.sApR".to_owned(), &mut document.site.s_ap_r),
        "higher-ground-storey" => (format!("buildings[id={}].storeys[id={}].heightM", building.id, building.storeys[0].id), &mut building.storeys[0].height_m),
        "weak-x-direction" => (format!("buildings[id={}].systems[id={}].baseShearResistanceN", building.id, building.systems[0].id), &mut building.systems[0].base_shear_resistance_n),
        other => panic!("no edit {other}"),
    };
    assert_eq!((edit["path"].as_str(), edit["before"].as_f64()), (Some(id.as_str()), Some(*field)));
    *field = edit["after"].as_f64().expect("after");
    document
}

/// 🔢️ The listed rows have the listed utilisations, and exactly the listed rows fail.
fn holds(name: &str, document: &En1998Snapshot, utilisation: &Value, failing: &Value) {
    let (table, report) = (table(), report_of(document));
    let id = |row: &Value| format!("en1998.1.{}.{}", table["building"].as_str().expect("building"), row.as_str().expect("row"));
    for (row, expected) in table["rows"].as_array().expect("rows").iter().zip(utilisation.as_array().expect("utilisations")) {
        let found = report.checks.iter().find(|check| check.id == id(row)).unwrap_or_else(|| panic!("{name}: no row {row}"));
        assert!((found.utilization - expected.as_f64().expect("number")).abs() < 6.0e-5, "{name} {row}: {} instead of {expected}", found.utilization);
    }
    let mut failed: Vec<String> = report.checks.iter().filter(|check| check.status == norm::CheckStatus::Fail).map(|check| check.id.clone()).collect();
    failed.sort();
    assert_eq!(failed, failing.as_array().expect("failing").iter().map(id).collect::<Vec<_>>(), "{name}");
}

#[test]
fn the_edits_of_the_web_page_give_the_listed_numbers_and_move_only_what_they_change() {
    let (table, before) = (table(), opened());
    holds("opened", &before, &table["opened"], &serde_json::json!([]));
    let drawn = live_scene_of(&before, &report_of(&before));
    for edit in table["edits"].as_array().expect("edits") {
        let (name, document) = (edit["id"].as_str().expect("id"), edited(edit));
        holds(name, &document, &edit["utilisation"], &edit["failing"]);
        let scene = live_scene_of(&document, &report_of(&document));
        let ids = |scene: &StructuralScene| scene.entities.iter().map(|e| e.entity.id.clone()).filter(|id| id != scene::projection::SITE_ENTITY).collect::<Vec<_>>();
        assert_eq!(ids(&scene), ids(&drawn), "{name}");
        assert!(report_of(&document).checks.iter().all(|check| (0.0..10.0).contains(&check.utilization)), "{name}");
        let moved = scene.entities.iter().filter(|e| e.entity.id.contains(":col-")).any(|e| drawn.entities.iter().any(|old| old.entity.id == e.entity.id && old.geometry != e.geometry));
        assert_eq!(moved, edit["reshaped"].as_bool().expect("reshaped"), "{name}");
    }
}

#[test]
fn the_oracle_confirms_the_edits_of_the_web_page() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🔮️oracles/🌍️web-edits/🐍️.py");
    let answer: Value = serde_json::from_slice(&norm::python_oracle::run_ok(script, &[], Some(TABLE.as_bytes())).stdout).expect("the answer decodes");
    assert_eq!(answer, serde_json::json!({ "ok": true, "wrong": [] }));
}
