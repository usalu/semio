//! 🧪️ Exact answer identifiers and private view facets cannot collide.
use super::*;
use crate::schema::definition::FormsDefinition;

fn member<'a>(value: &'a Value, key: &str) -> &'a Value { value.as_object().unwrap().get(key).unwrap() }

#[test]
fn exact_ids_and_view_facets_are_independent() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🔣️addresses.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let definition: FormsDefinition = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(member(&fixture, "definition")), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut snapshot = FormsSnapshot::default();
    snapshot.definition = definition;
    let mut state = FormsTryWindowTransient::default();
    for edit in member(&fixture, "edits").as_array().unwrap() {
        let fields = edit.as_object().unwrap();
        let text = |key| fields.get(key).and_then(Value::as_str).map(str::to_owned);
        let payload = SetTryValue { key: text("key").unwrap(), facet: text("facet"), operation: text("operation"), option_value: text("optionValue"), ..Default::default() };
        state = apply_single(&snapshot, &state, &payload, &semio_framework_pack_json::to_string(member(edit, "value"))).unwrap();
    }
    for (key, value) in member(&fixture, "answers").as_object().unwrap().iter() {
        assert_eq!(state.try_values.value(key).as_ref(), Some(value), "{key}");
    }
    for (key, expected) in member(&fixture, "views").as_object().unwrap().iter() {
        let actual = state.view_values.value(key).unwrap();
        for (facet, value) in expected.as_object().unwrap().iter() {
            let found = member(&actual, facet);
            if let Some(number) = value.as_f64() { assert_eq!(found.as_f64(), Some(number), "{facet}"); } else { assert_eq!(found, value, "{facet}"); }
        }
    }
    let saved = crate::editor::forms::modes::blueprint::windows::try_wizard::persisted(&snapshot.definition, &Default::default(), &state);
    let saved_answers = semio_framework_pack_json::parse(&saved.answers_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (key, value) in member(&fixture, "answers").as_object().unwrap().iter() {
        assert_eq!(saved_answers.as_object().unwrap().get(key), Some(value), "{key}");
    }
    let restored = crate::editor::forms::modes::blueprint::windows::try_wizard::persisted_answers(&snapshot.definition, &saved.answers_json);
    for (key, _) in member(&fixture, "answers").as_object().unwrap().iter() { assert!(restored.get(key).is_some(), "{key}"); }
}

#[test]
fn queued_whole_answers_do_not_replace_view_edits() {
    let view = TryValueWork::Single { payload: SetTryValue { key: "pet".into(), facet: Some("filter".into()), ..Default::default() }, source: Arc::from("\"needle\"") };
    assert_eq!(view.question(), None);
    assert_eq!(view.replaces(), None);
}

#[test]
fn refusal_notice_survives_full_answer_budgets() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🔣️addresses.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let ceilings = member(&fixture, "ceilings");
    let count = member(ceilings, "entries").as_f64().unwrap() as usize;
    let bytes = member(ceilings, "bytes").as_f64().unwrap() as usize;
    assert_eq!(count, MAX_TRY_VALUE_ENTRIES);
    assert_eq!(bytes, answering::MAX_ANSWERS_BYTES);
    let mut full = FormsTryWindowTransient::default();
    for index in 0..count { full.try_values = with_raw(&full.try_values, &format!("q{index}"), "0"); }
    let notice = bound_reached(&full, "pet#bound", "answerBytes", 900000).unwrap();
    assert_eq!(notice.try_values.len(), count);
    assert_eq!(notice.notice.as_ref().unwrap().question_id, "pet#bound");
    let raw = format!("\"{}\"", "x".repeat(bytes - 3));
    let full = FormsTryWindowTransient { try_values: with_raw(&FormsTryValues::default(), "q", &raw), ..Default::default() };
    assert_eq!(retained_bytes(&full.try_values), bytes);
    let notice = bound_reached(&full, "pet#bound", "answerBytes", 900000).unwrap();
    assert_eq!(retained_bytes(&notice.try_values), bytes);
    assert_eq!(notice.notice.as_ref().unwrap().limit, "900000");
}

#[test]
fn idle_queue_releases_a_mismatched_head() {
    let baseline = FormsTryWindowTransient::default();
    let mut queue = TryQueue { pending: Vec::new(), head: Some(TryHead { baseline_root_token: baseline.try_values.root_token(), baseline_revision: baseline.try_values.revision(), baseline_view_root: baseline.view_values.root_token(), baseline_view_revision: baseline.view_values.revision(), baseline_notice: None, values: baseline.clone() }) };
    let changed = FormsTryWindowTransient { try_values: with_raw(&baseline.try_values, "q", "1"), ..baseline };
    let (work, head) = queue.take(&changed);
    assert!(work.is_empty() && head.is_none() && queue.head.is_none());
}

fn same_facets(actual: &Value, expected: &Value) {
    let actual = actual.as_object().unwrap();
    let expected = expected.as_object().unwrap();
    assert_eq!(actual.len(), expected.len());
    for (key, value) in expected.iter() {
        let found = actual.get(key).unwrap();
        if let Some(number) = value.as_f64() { assert_eq!(found.as_f64(), Some(number), "{key}"); } else { assert_eq!(found, value, "{key}"); }
    }
}

#[test]
fn changed_choice_filters_reset_only_their_own_offset() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🔣️filter-offset.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let definition: FormsDefinition = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(member(&fixture, "definition")), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut snapshot = FormsSnapshot::default();
    snapshot.definition = definition;
    let mut state = FormsTryWindowTransient::default();
    for edit in member(&fixture, "edits").as_array().unwrap() {
        let fields = edit.as_object().unwrap();
        let text = |key| fields.get(key).and_then(Value::as_str).map(str::to_owned);
        let payload = SetTryValue { key: text("key").unwrap(), facet: text("facet"), operation: text("operation"), option_value: text("optionValue"), ..Default::default() };
        state = apply_single(&snapshot, &state, &payload, &semio_framework_pack_json::to_string(member(edit, "value"))).unwrap();
        if let Some(expected) = fields.get("expect") {
            let actual = state.view_values.value(&payload.key);
            if expected.is_null() { assert!(actual.is_none()); } else { same_facets(&actual.unwrap(), expected); }
        }
    }
    for (key, value) in member(&fixture, "answers").as_object().unwrap().iter() { assert_eq!(state.try_values.value(key).as_ref(), Some(value)); }
    same_facets(&state.view_values.value("r").unwrap(), member(&fixture, "otherView"));
}

#[test]
fn referenced_choices_preserve_values_and_refuse_stale_edits() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../✍️answering/🔣️references.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let cases = member(&fixture, "cases").as_array().unwrap();
    let options = cases.iter().map(|case| format!("{{\"value\":{},\"label\":\"Choice\"}}", semio_framework_pack_json::to_string(member(case, "value")))).collect::<Vec<_>>().join(",");
    let definition = format!("{{\"steps\":[{{\"id\":\"s\",\"title\":\"\",\"blocks\":[{{\"id\":\"single\",\"kind\":\"single\",\"allowOther\":true,\"label\":\"Single\",\"options\":[{options}]}},{{\"id\":\"multi\",\"kind\":\"multi\",\"label\":\"Multi\",\"options\":[{options}]}},{{\"id\":\"rank\",\"kind\":\"ranking\",\"label\":\"Rank\",\"options\":[{options}]}},{{\"id\":\"matrix\",\"kind\":\"matrix\",\"label\":\"Matrix\",\"options\":[{options}],\"rows\":[{options}]}}]}}]}}");
    let mut snapshot = FormsSnapshot::default();
    snapshot.definition = semio_framework_pack_json::from_json_str(&definition, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let reference = member(&cases[1], "reference").as_str().unwrap();
    let value = member(&cases[1], "value");
    let encoded = semio_framework_pack_json::to_string(&Value::from(reference));
    let mut state = FormsTryWindowTransient::default();
    let single = SetTryValue { key: "single".into(), operation: Some("selectRef".into()), ..Default::default() };
    state = apply_single(&snapshot, &state, &single, &encoded).unwrap();
    assert_eq!(state.try_values.value("single").as_ref(), Some(value));
    let multi = SetTryValue { key: "multi".into(), operation: Some("toggleRef".into()), option_value: Some(reference.into()), ..Default::default() };
    state = apply_single(&snapshot, &state, &multi, "null").unwrap();
    assert_eq!(state.try_values.value("multi").unwrap().as_array().unwrap()[0], *value);
    let rank = SetTryValue { key: "rank".into(), operation: Some("rankUpRef".into()), option_value: Some(reference.into()), ..Default::default() };
    state = apply_single(&snapshot, &state, &rank, "null").unwrap();
    assert_eq!(state.try_values.value("rank").unwrap().as_array().unwrap()[0], *value);
    let matrix = SetTryValue { key: "matrix".into(), operation: Some("matrixRef".into()), param_key: Some(reference.into()), ..Default::default() };
    state = apply_single(&snapshot, &state, &matrix, &encoded).unwrap();
    assert_eq!(state.try_values.value("matrix").unwrap().as_object().unwrap().get(value.as_str().unwrap()), Some(value));
    let stale = SetTryValue { key: "single".into(), operation: Some("selectRef".into()), ..Default::default() };
    let bad = semio_framework_pack_json::to_string(&Value::from(format!("0.{}", reference.split_once('.').unwrap().1)));
    assert!(apply_single(&snapshot, &state, &stale, &bad).is_err());
    assert_eq!(state.try_values.value("single").as_ref(), Some(value));
    let reserved = member(&cases[4], "reference").as_str().unwrap();
    let encoded_reserved = semio_framework_pack_json::to_string(&Value::from(reserved));
    state = apply_single(&snapshot, &state, &single, &encoded_reserved).unwrap();
    assert_eq!(state.try_values.value("single").and_then(|value| value.as_str().map(str::to_string)).as_deref(), Some("__other__"));
    let explicit_other = semio_framework_pack_json::to_string(&Value::from("__other__"));
    state = apply_single(&snapshot, &state, &single, &explicit_other).unwrap();
    assert!(state.try_values.value("single").unwrap().as_object().is_some());
    let reserved_multi = SetTryValue { key: "multi".into(), operation: Some("toggleRef".into()), option_value: Some(reserved.into()), ..Default::default() };
    state = apply_single(&snapshot, &state, &reserved_multi, "null").unwrap();
    assert!(state.try_values.value("multi").unwrap().as_array().unwrap().iter().any(|value| value.as_str() == Some("__other__")));
}
