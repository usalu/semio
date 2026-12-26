//! 🔢️ Typing a value by label or key and the marked value (`🧫️fixtures/🔢️typed-values`).
//! @see [`super::super`]

use super::*;
use semio_framework_test_fixtures::fixture_path;

fn text<'a>(value: &'a DslValue, key: &str) -> &'a str {
    value.get(key).and_then(DslValue::as_str).unwrap_or_default()
}

fn list<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    value.get(key).and_then(DslValue::as_array).unwrap_or_default()
}

fn fixture() -> DslValue {
    let raw = std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/🔢️typed-values/🔣️.json")).expect("shared fixture");
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

#[semio_framework_async_macros::async_test]
async fn a_typed_name_means_one_value_or_names_the_candidates() {
    for case in list(&fixture(), "cases") {
        let typed = text(case, "typed");
        let fields = list(case, "fields");
        let values: Vec<(&str, Vec<String>)> = list(case, "names").iter().enumerate().filter_map(|(at, event)| event.as_str().map(|event| (event, value_names(fields.get(at).and_then(DslValue::as_str).unwrap_or_else(|| event.trim_start_matches("set.")), event)))).collect();
        let named: Vec<(&str, &[String])> = values.iter().map(|(event, names)| (*event, names.as_slice())).collect();
        let got = named_value(&named, typed.rsplit_once(' ').expect("name and number").0);
        let candidates: Vec<String> = list(case, "ambiguous").iter().filter_map(|event| event.as_str().map(str::to_string)).collect();
        let want = match case.get("event").and_then(DslValue::as_str) {
            Some(event) => NamedValue::One(event.to_string()),
            None if candidates.is_empty() => NamedValue::Unknown,
            None => NamedValue::Ambiguous(candidates),
        };
        assert_eq!(got, want, "{typed}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_offered_value_is_reached_by_label_key_and_mark() {
    for entry in list(&fixture(), "states") {
        let (interaction, state) = (text(entry, "interaction"), text(entry, "state"));
        let mut session = start_session(interaction, CadPaneId::Shape).unwrap_or_else(|| panic!("{interaction} starts"));
        session.state = state.to_string();
        let offered = offered_values(&session);
        assert_eq!(offered.iter().filter(|value| value.marked).count(), usize::from(!offered.is_empty()), "{interaction} {state}: one mark");
        for value in list(entry, "values") {
            let event = text(value, "event");
            if offered.iter().all(|known| known.event != event) {
                continue;
            }
            for name in [text(value, "en"), text(value, "de")] {
                assert_eq!(typed_value(&session, &format!("{name} 1,5")), Some(TypedValue::Set(event.to_string(), 1.5)), "{interaction} {state}: {name}");
            }
            if let Some(key) = value.get("key").and_then(DslValue::as_str) {
                assert!(keyed_transitions(&session).iter().any(|transition| transition.key == key && transition.event_kind == event), "{interaction} {state}: authored key {key} discovers {event}");
                assert_eq!(typed_value(&session, &format!("{key} 2")), Some(TypedValue::Set(event.to_string(), 2.0)), "{interaction} {state}: key {key}");
            }
            assert!(mark_value(&mut session, event), "{interaction} {state}: {event} is markable");
            assert_eq!(parse_repl_line_for("3", Some(&session)), Some((event.to_string(), Some(DslValue::float(3.0)))), "{interaction} {state}: a bare number sets the marked {event}");
        }
        if offered.len() > 1 {
            session.context.0.remove("markedValue");
            assert!(step_value(&mut session, -1));
            let marked = offered_values(&session).into_iter().position(|value| value.marked);
            assert_eq!(marked, Some(offered.len() - 1), "{interaction} {state}: the mark goes around");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn sphere_diameter_key_arms_entry_without_bypassing_its_guard() {
    let mut session = start_session("solid.sphere", CadPaneId::Shape).expect("sphere interaction");
    session.state = "radius".into();
    let diameter_key = keyed_transitions(&session).into_iter().find(|transition| transition.event_kind == "set.diameter").expect("diameter key is discoverable");
    assert_eq!(diameter_key.key, "d");
    assert!(mark_value(&mut session, "set.diameter"));
    assert_eq!(parse_repl_line_for("2.75", Some(&session)), Some(("set.diameter".into(), Some(DslValue::float(2.75)))));
    assert!(apply_event(&mut session, "set.diameter", Some(&DslValue::float(0.02))));
    assert_eq!(session.state, "radius");
    assert!(session.context.0.get("radius").is_none());
    assert!(apply_event(&mut session, "set.diameter", Some(&DslValue::float(2.75))));
    assert_eq!(session.state, "committed");
    assert_eq!(session.context.0.get("radius").and_then(DslValue::as_f64), Some(1.375));
}
