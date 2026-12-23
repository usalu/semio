use super::*;
use semio_framework_value::DslValue;
use semio_ui_locale::LocalizedLabel;

fn fixture() -> DslValue {
    semio_framework_pack_json::from_json_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️engagement-keys/🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("engagement keys fixture")
}

fn transition(key: &str, event: &str) -> KeyedTransition {
    KeyedTransition { key: key.into(), label: LocalizedLabel::data(event.to_string()), event_kind: event.into() }
}

#[test]
fn typed_numbers_take_a_point_or_a_comma() {
    for row in fixture().get("numbers").and_then(DslValue::as_array).expect("numbers") {
        let text = row.get("text").and_then(DslValue::as_str).expect("text");
        assert_eq!(parse_number(text), row.get("value").and_then(DslValue::as_f64), "{text:?}");
    }
}

#[test]
fn an_exact_key_wins_over_an_event_id() {
    let transitions = [transition("b", "c"), transition("c", "set.cover"), transition("x", "cancel")];
    assert_eq!(keyed(&transitions, "c").map(|found| found.event_kind.as_str()), Some("set.cover"));
    assert_eq!(keyed(&transitions, "C").map(|found| found.event_kind.as_str()), Some("set.cover"));
    assert_eq!(keyed(&transitions, "cancel").map(|found| found.event_kind.as_str()), Some("cancel"));
    assert!(keyed(&transitions, "canc").is_none());
}

#[test]
fn confirming_and_leaving_keys_bind_their_named_keys() {
    assert_eq!(shortcut("f").as_deref(), Some("f,enter"));
    assert_eq!(shortcut("x").as_deref(), Some("x,escape"));
    assert_eq!(shortcut("u").as_deref(), Some("u,backspace"));
    assert_eq!(shortcut("Tab").as_deref(), Some("tab"));
    assert_eq!(shortcut("]").as_deref(), Some("]"));
    assert_eq!(shortcut("RightClick"), None);
}
