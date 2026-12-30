//! 🧪️ Every refused draft names its cause, its line and the refused entry, and its notice reads in English and in German.

use super::drafts::DraftCause;
use crate::commands::set_field::{entry, SetField};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_plugin::Fault;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;
use std::collections::BTreeSet;

const CASES: &str = include_str!("../../../../🧪️tests/🧫️fixtures/✍️draft-refusals/🔣️.json");
const DOCUMENT: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json");

fn document(edits: &Value) -> Iso16757Snapshot {
    let mut tree: Value = serde_json::from_str(DOCUMENT).expect("document");
    for edit in edits.as_array().expect("edits") {
        let place = tree.pointer_mut(edit["at"].as_str().expect("at")).expect("place");
        match edit["repeat"].as_u64() {
            Some(times) => *place = Value::Array(vec![place[0].clone(); times as usize]),
            None => *place = edit["value"].clone(),
        }
    }
    from_json_str(&tree.to_string(), JsonMemberPolicy::Reject).expect("edited document")
}

#[test]
fn a_refused_draft_names_its_cause_and_line_in_both_languages() {
    let definitions = semio_framework::fault_notice_definitions(crate::export_faults::notices());
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("cases");
    let mut seen = BTreeSet::new();
    for case in &cases {
        let id = case["id"].as_str().expect("id");
        let payload = SetField { path: case["path"].as_str().expect("path").into(), value_json: case["text"].as_str().expect("text").into() };
        let found = entry(&document(&case["edits"]), &payload);
        let refusal = &case["refusal"];
        if refusal.is_null() {
            assert!(found.is_ok(), "{id}: {found:?}");
            continue;
        }
        let fault = Fault::from(found.expect_err(id));
        assert_eq!(Some(fault.code.0.as_str()), refusal["code"].as_str(), "{id}");
        assert_eq!(fault.span.as_ref().map(|span| u64::from(span.line)), refusal["line"].as_u64(), "{id}");
        assert_eq!(fault.param("value"), refusal["value"].as_str(), "{id}");
        let [english, german] = [Locale::En, Locale::De].map(|locale| semio_framework::fault_notice_text(&definitions, &fault.code.0, fault.params.as_deref(), Terminology::Native, locale).expect(id));
        assert!(english != german && !english.contains('{') && !german.contains('{'), "{id}: {english} / {german}");
        seen.insert(fault.code.0.clone());
    }
    let unread: Vec<_> = DraftCause::ALL.map(DraftCause::code).into_iter().filter(|code| !seen.contains(*code)).collect();
    assert_eq!(unread, [DraftCause::ShapeNumber.code()], "JSON has no number that is not finite; every other cause has a case");
}
