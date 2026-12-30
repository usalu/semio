//! 🧪️ The shared vectors of shuffling, the schedule and the thank-you link against the Rust core.
use super::{hash, order};
use crate::answering::schedule_notice;
use crate::schema::definition::{is_thanks_link, schedule, schedule_instant, settings_refusal, FormsSchedule, FormsSettings};
use semio_framework_pack_json::{JsonMemberPolicy, Value};

fn fixture() -> Value { semio_framework_pack_json::parse(include_str!("🧫️fixtures/🔣️.json"), JsonMemberPolicy::Reject).expect("settings fixture") }
fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] { value.as_object().and_then(|object| object.get(key)).and_then(Value::as_array).map(Vec::as_slice).expect(key) }
fn member<'a>(value: &'a Value, key: &str) -> &'a Value { value.as_object().and_then(|object| object.get(key)).expect(key) }
fn text<'a>(value: &'a Value, key: &str) -> &'a str { member(value, key).as_str().expect(key) }
fn number(value: &Value, key: &str) -> f64 { member(value, key).as_f64().expect(key) }
fn settings(value: &Value) -> FormsSettings { semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(value), JsonMemberPolicy::Reject).expect("settings") }

#[test]
fn orders() {
    assert_eq!(hash(b"", 0), 0);
    for entry in list(&fixture(), "orders") {
        let expected: Vec<usize> = list(entry, "expect").iter().filter_map(Value::as_f64).map(|index| index as usize).collect();
        assert_eq!(order(number(entry, "seed") as u32, text(entry, "key"), number(entry, "count") as usize), expected);
    }
}

#[test]
fn schedules() {
    let fixture = fixture();
    for entry in list(&fixture, "instants") { assert_eq!(schedule_instant(text(entry, "value")), Some(number(entry, "millis") as i64)); }
    for value in list(&fixture, "invalidInstants") { assert_eq!(schedule_instant(value.as_str().expect("instant")), None); }
    for entry in list(&fixture, "schedules") {
        let now = schedule_instant(text(entry, "now")).expect("now") as u64;
        let expected = match text(entry, "expect") { "upcoming" => FormsSchedule::Upcoming, "ended" => FormsSchedule::Ended, _ => FormsSchedule::Open };
        assert_eq!(schedule(Some(&settings(member(entry, "settings"))), now), expected, "{}", text(entry, "name"));
    }
    for entry in list(&fixture, "refusedSchedules") { assert!(settings_refusal(&settings(entry)).is_some()); }
    for entry in list(&fixture, "notices") {
        let upcoming = member(entry, "upcoming").as_bool().expect("upcoming");
        assert_eq!(schedule_notice(upcoming, text(entry, "time"), false), text(entry, "en"));
        assert_eq!(schedule_notice(upcoming, text(entry, "time"), true), text(entry, "de"));
    }
}

#[test]
fn pages() {
    for page in list(&fixture(), "pages") {
        let blocks: Vec<crate::FormQuestion> = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(member(page, "questions")), JsonMemberPolicy::Reject).expect("questions");
        let fixed: Vec<&str> = list(page, "fixed").iter().filter_map(Value::as_str).collect();
        let hidden: Vec<&str> = page.as_object().and_then(|object| object.get("hidden")).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        let shown: Vec<&crate::FormQuestion> = blocks.iter().filter(|question| !hidden.contains(&question.id.as_str())).collect();
        let result = super::questions(number(page, "seed") as u32, text(page, "key"), &blocks, shown.clone());
        let movable: Vec<&str> = shown.iter().map(|question| question.id.as_str()).filter(|id| !fixed.contains(id)).collect();
        let expected: Vec<&str> = order(number(page, "seed") as u32, text(page, "key"), movable.len()).into_iter().map(|index| movable[index]).collect();
        assert_eq!(result.iter().map(|question| question.id.as_str()).filter(|id| !fixed.contains(id)).collect::<Vec<_>>(), expected);
        for id in fixed { assert_eq!(result.iter().position(|question| question.id == id), shown.iter().position(|question| question.id == id)); }
    }
}

#[test]
fn links() {
    for entry in list(&fixture(), "links") { assert_eq!(is_thanks_link(text(entry, "address")), member(entry, "accepted").as_bool().expect("accepted"), "{}", text(entry, "address")); }
}
