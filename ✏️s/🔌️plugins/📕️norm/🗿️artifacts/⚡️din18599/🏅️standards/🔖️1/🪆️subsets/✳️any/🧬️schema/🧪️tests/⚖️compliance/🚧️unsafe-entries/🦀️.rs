//! 🚧️ Entries that once made a building look better than it is: each committed case with the value, limit and verdict of the independent balance. See [`super`].

use super::*;
use serde_json::Value;

/// ✏️ The example of a case with its edits, applied in the order of the oracle's `edited_example`.
fn edited(case: &Value) -> Din18599Snapshot {
    let text = match case["example"].as_str().unwrap() {
        "compliant-detached" => examples::compliant_detached::PRIMARY_TEXT,
        "compliant-two-zone" => examples::compliant_two_zone::PRIMARY_TEXT,
        "cooled-office" => examples::cooled_office::PRIMARY_TEXT,
        other => panic!("{other}"),
    };
    let document = <Din18599Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).unwrap();
    let mut tree = serde_json::to_value(document).unwrap();
    let merge = |target: &mut Value, fields: &Value| fields.as_object().unwrap().iter().for_each(|(name, value)| target[name.as_str()] = value.clone());
    let listed = |key: &str| case[key].as_object().into_iter().flatten();
    let elements = tree["elements"].as_array_mut().unwrap();
    elements.retain(|e| !case["without"].as_array().is_some_and(|ids| ids.contains(&e["id"])));
    for addition in case["add"].as_array().into_iter().flatten() {
        let mut element = elements.iter().find(|e| e["id"] == addition["like"]).unwrap().clone();
        merge(&mut element, &addition["fields"]);
        elements.push(element);
    }
    for (kind, fields) in listed("kinds") {
        elements.iter_mut().filter(|e| e["kind"] == kind.as_str()).for_each(|e| merge(e, fields));
    }
    for collection in ["elements", "zones"] {
        for (id, fields) in listed(collection) {
            merge(tree[collection].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == id.as_str()).unwrap(), fields);
        }
    }
    for (name, value) in listed("document") {
        let target = &mut tree[name.as_str()];
        if target.is_object() { merge(target, value) } else { *target = value.clone() }
    }
    serde_json::from_value(tree).unwrap()
}

fn cases(section: &str) -> Vec<Value> {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🚧️unsafe-entries.json")).unwrap();
    fixture[section].as_array().unwrap().clone()
}

fn close(actual: f64, expected: &Value, name: &Value) {
    let expected = expected.as_f64().unwrap();
    assert!((actual - expected).abs() <= expected.abs() * 1e-9, "{name}: {actual} != {expected}");
}

#[test]
fn an_unsafe_entry_never_carries_a_pass_and_a_complete_document_keeps_its_verdict() {
    let cases = cases("envelope");
    assert_eq!(cases.len(), 30);
    for case in &cases {
        let (name, expected, report) = (&case["name"], &case["expected"], evaluate_document(&edited(case)));
        let check = report.checks.iter().find(|check| check.id.starts_with(case["check"].as_str().unwrap()) && check.id != "din18599.geg.mean-u.basis").unwrap_or_else(|| panic!("{name}"));
        close(check.computed.value, &expected["value"], name);
        close(check.limit.value, &expected["limit"], name);
        match expected["verdict"].as_str().unwrap() {
            "pass" => assert!(within_cited_limit(check), "{name}: {:?} {}", check.status, check.explanation.en),
            "fail" => assert_eq!(check.status, CheckStatus::Fail, "{name}"),
            "open" => {
                assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{name}");
                assert!(check.remedies.is_empty() && !check.explanation.en.contains("Unverified basis, not a compliant verdict: "), "{name}: only the registry holds it back: {}", check.explanation.en);
                assert!(decimals_follow_the_language(&check.explanation), "{name}: {:?}", check.explanation);
            }
            other => panic!("{other}"),
        }
        if expected["basisOpen"] == true {
            assert_eq!(row(&report, "din18599.geg.mean-u.basis").status, CheckStatus::UnverifiedBasis, "{name}");
        }
    }
}

#[test]
fn an_unsafe_entry_never_lowers_the_energy_unseen() {
    let cases = cases("energy");
    assert_eq!(cases.len(), 7);
    for case in &cases {
        let (name, document) = (&case["name"], edited(case));
        let balance = derive_balance(&document);
        close(balance.q_h_nd_kwh, &case["expected"]["qHKwh"], name);
        close(balance.q_p_kwh, &case["expected"]["qPKwh"], name);
        let report = evaluate_document(&document);
        assert_eq!(report.checks.iter().any(|check| check.id == "din18599.2.balance-input-basis"), case["disclosed"] == true, "{name}");
    }
}

/// 🌐️ A cube, a flat box and a long box need more surface than the bound; a slab of 30 m by 20 m has exactly 200 m² more than 5 m from its edge.
#[test]
fn the_geometric_bounds_stay_below_real_bodies() {
    for (a, b, c) in [(10.0, 10.0, 10.0), (14.0, 10.0, 2.6), (100.0, 5.0, 3.0)] {
        assert!(crate::least_enclosing_area_m2(a * b * c) < 2.0 * (a * b + b * c + a * c));
    }
    let radius = 4.0_f64;
    assert!((crate::least_enclosing_area_m2(4.0 / 3.0 * std::f64::consts::PI * radius.powi(3)) - 4.0 * std::f64::consts::PI * radius.powi(2)).abs() < 1e-9);
    for (length, width) in [(30.0, 20.0), (60.0, 11.0), (100.0, 100.0)] {
        let interior = (length - 10.0) * (width - 10.0);
        assert!(crate::least_slab_edge_m2(interior) < length * width - interior);
    }
}
