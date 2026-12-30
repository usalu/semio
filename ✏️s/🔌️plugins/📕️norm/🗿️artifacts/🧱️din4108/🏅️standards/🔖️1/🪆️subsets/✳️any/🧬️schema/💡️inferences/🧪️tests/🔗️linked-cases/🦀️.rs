//! 🔗️ A design case that names an envelope element follows every edit of the element ids: the retained report equals the full evaluation after each step.

use crate::{evaluate, live, Din4108Units};
use semio_s_artifact_norm_din4108_model::{CaseNumber, CaseRow, CaseText, Din4108Snapshot};
use semio_s_plugin_norm_compliance::incremental_evaluation::{owned, CancelToken, UnitSource};
use semio_s_plugin_norm_compliance::{CheckStatus, LiveRequest};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn document(fixture: &serde_json::Value) -> Din4108Snapshot {
    let case = &fixture["case"];
    let texts = case["texts"].as_object().unwrap().iter().map(|(id, value)| CaseText { id: id.clone(), value: value.as_str().unwrap().into() }).collect();
    let numbers = case["numbers"].as_object().unwrap().iter().map(|(id, value)| CaseNumber { id: id.clone(), value: value.as_f64().unwrap() }).collect();
    let row = CaseRow { id: "reserve".into(), label_en: "Reserve".into(), label_de: "Reserve".into(), entry_id: case["entry"].as_str().unwrap().into(), numbers, texts };
    Din4108Snapshot { cases: vec![row], ..Din4108Snapshot::default() }
}

#[test]
fn a_linked_case_follows_every_edit_of_the_element_ids() {
    let fixture = fixture();
    let start = document(&fixture);
    let request = LiveRequest::of_thread(CancelToken::never());
    for step in fixture["steps"].as_array().unwrap() {
        let ids: Vec<&str> = step["elements"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
        let mut current = start.clone();
        current.elements.truncate(ids.len());
        assert_eq!(current.elements.len(), ids.len(), "{}", step["id"]);
        for (element, id) in current.elements.iter_mut().zip(ids) {
            element.id = id.into();
        }
        let report = live::report(&current, &request);
        let case = report.checks.iter().find(|check| check.id.ends_with(".reserve")).unwrap_or_else(|| panic!("{}: the case has no row", step["id"]));
        assert_eq!(case.status == CheckStatus::UnverifiedBasis, step["open"].as_bool().unwrap(), "{}: {}", step["id"], case.explanation.en);
        assert_eq!(*report, owned::<Din4108Units>(&current, evaluate(&current)), "{}", step["id"]);
    }
}

#[test]
fn only_the_ids_of_the_elements_reach_a_linked_case() {
    let fixture = fixture();
    let reads = |document: &Din4108Snapshot| Din4108Units::units(document).into_iter().find(|unit| unit.id.0 == "cases:reserve").expect("the case unit").reads;
    let mut document = document(&fixture);
    let linked = reads(&document);
    assert!(linked.covers("elements.1.id") && !linked.overlaps("elements.1.layers.0.thicknessM"));
    document.cases[0].entry_id = "DINA-01".into();
    assert!(!reads(&document).overlaps("elements.1.id"), "a case without a link stays clean");
}
