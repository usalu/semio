use semio_ui_contract_values::*;
use semio_ui_contract_values::testkit::*;
use std::mem::size_of;
use semio_ui_contract_budget::*;
use semio_ui_contract_text::{UiText, UI_TEXT_CLIP_MARK};
use semio_framework_test_fixtures::fixture_text;

fn ui_text(value: &str) -> UiText {
    UiText::try_from_str(value).expect("bounded fixture text")
}

#[test]
fn a_refused_push_says_whether_the_order_or_the_room_was_wrong() {
    let _arena = UiArenaFixture::new();
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚦️map-push/🔣️.json")).expect("map push fixture");
    for row in law["rows"].as_array().expect("rows") {
        let mut map = UiFixedMap::default();
        for key in row["held"].as_array().expect("held") {
            map.try_push(ui_text(key.as_str().expect("key")), UiValue::Null).expect("ascending fixture key");
        }
        let refused = map.try_push(ui_text(row["next"].as_str().expect("next")), UiValue::Null).err();
        let cause = refused.as_ref().map(|refusal| match refusal.cause { UiFixedMapPushCause::OutOfOrder => "outOfOrder", UiFixedMapPushCause::NoRoom => "noRoom" });
        assert_eq!(cause, row["cause"].as_str(), "{}", row["name"]);
        assert!(refused.is_none_or(|refusal| refusal.to_string().contains(row["says"].as_str().expect("says"))), "{}", row["name"]);
    }
}

#[test]
fn readonly_arena_pages_preserve_actual_borrowed_values() {
    let _arena = UiArenaFixture::new();
    let list = ui_list([UiValue::Bool(true), UiValue::Bool(false)]);
    let other = ui_list([UiValue::Bool(true)]);
    let map = ui_map([("key".to_owned(), UiValue::Null)]);
    let arena = ui_value_arena_registry().borrow().unwrap().unwrap();
    let list_handle = list.handle.unwrap();
    let map_handle = map.handle.unwrap();
    let (head, count) = arena.borrowed_collection(list_handle).unwrap();
    assert_eq!(count, 2);
    let (next, value) = arena.borrowed_page(list_handle, head).unwrap();
    assert!(matches!(value, UiPageValue::List(UiValue::Bool(true))));
    let (end, value) = arena.borrowed_page(list_handle, next).unwrap();
    assert!(matches!(value, UiPageValue::List(UiValue::Bool(false))));
    assert_eq!(end, UI_VALUE_NONE);
    assert!(arena.borrowed_page(map_handle, head).is_none());
    assert!(arena.borrowed_page(other.handle.unwrap(), head).is_none());
    assert!(arena.borrowed_page(list_handle, UI_VALUE_NONE).is_none());
}

fn ui_list(values: impl IntoIterator<Item = UiValue>) -> UiList {
    let mut builder = UiListBuilder::try_new().expect("fixed list builder");
    for value in values {
        builder.push(value).expect("fixed list page");
    }
    builder.finish()
}

fn ui_map(entries: impl IntoIterator<Item = (String, UiValue)>) -> UiMap {
    let mut entries: Vec<_> = entries.into_iter().collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    let mut builder = UiMapBuilder::try_new().expect("fixed map builder");
    for (key, value) in entries {
        builder.push(key, value).expect("fixed map page");
    }
    builder.finish()
}

#[allow(clippy::needless_pass_by_value)]
fn value_round_trips(value: UiValue) {
    let first = serde_json::to_string(&value).expect("serialize");
    let deserialized: UiValue = serde_json::from_str(&first).expect("deserialize");
    let second = serde_json::to_string(&deserialized).expect("re-serialize");
    assert_eq!(first, second);
    assert_eq!(value, deserialized);
}
#[test]
fn fixed_owners_keep_bounded_payloads_off_the_stack() {
    assert!(size_of::<UiFixedBytes>() <= size_of::<usize>() * 3);
    let paged: serde_json::Value = serde_json::from_str(include_str!("../../../../../🌱️value/📋️list/🧪️tests/🧫️fixtures/📏️exact-final-extent.json")).unwrap();
    assert_eq!(size_of::<UiFixedList<UiFixedBytes>>(), size_of::<usize>() * paged["ownerWords"].as_u64().unwrap() as usize);
    assert_eq!(size_of::<UiFixedList<[u8; 32769], 1>>(), size_of::<UiFixedList<u8, 65536>>());
    assert!(size_of::<UiValueArena>() <= size_of::<usize>() * 24);
}

#[test]
fn fixed_bytes_admit_the_scene_packet_census_exactly() {
    let admitted = vec![7; UI_FIXED_BYTES];
    assert_eq!(UiFixedBytes::try_from_vec(admitted).expect("exact scene packet census").len(), UI_FIXED_BYTES);
    let rejected = vec![7; UI_FIXED_BYTES + 1];
    assert_eq!(UiFixedBytes::try_from_vec(rejected).expect_err("scene packet over census").len(), UI_FIXED_BYTES + 1);
}


#[test]
fn every_ui_value_shape_round_trips() {
    let _arena = UiArenaFixture::new();
    value_round_trips(UiValue::Null);
    value_round_trips(UiValue::Bool(true));
    value_round_trips(UiValue::Number(-3.5));
    value_round_trips(UiValue::Text(ui_text("hi")));
    value_round_trips(UiValue::List(ui_list([UiValue::Number(1.0), UiValue::Text(ui_text("two"))])));
    value_round_trips(UiValue::Map(ui_map([("id".to_string(), UiValue::Text(ui_text("widget"))), ("nested".to_string(), UiValue::List(ui_list([UiValue::Bool(false), UiValue::Null])))])));
}

#[test]
fn ui_value_default_is_null() {
    assert_eq!(UiValue::default(), UiValue::Null);
}

#[test]
fn fixed_page_max_plus_one_returns_the_exact_untransferred_owner() {
    let mut arena = UiValueArena::default();
    let handle = arena.reserve_collection(UiCollectionKind::List).expect("fixed list authority");
    for index in 0..UI_VALUE_AGGREGATE_ITEMS {
        arena.try_push_page(handle, UiPageValue::List(UiValue::Number(index as f64))).expect("fixed page admission");
    }
    let refused = UiPageValue::List(UiValue::Text(ui_text("exact-refusal-owner")));
    let refused = arena.try_push_page(handle, refused).expect_err("maximum plus one must refuse before transfer");
    assert!(matches!(refused, UiPageValue::List(UiValue::Text(text)) if text.as_str() == "exact-refusal-owner"));
}

#[test]
fn ascending_map_duplicate_refusal_preserves_key_and_value() {
    let _arena = UiArenaFixture::new();
    let mut builder = UiMapBuilder::try_new().expect("fixed map builder");
    builder.push("a".to_string(), UiValue::Number(1.0)).expect("first key");
    let (key, value) = builder.push("a".to_string(), UiValue::Text(ui_text("owner"))).expect_err("duplicate key must be inert");
    assert_eq!(key, "a");
    assert_eq!(value, UiValue::Text(ui_text("owner")));
}

#[test]
fn credited_alias_keeps_pages_live_after_original_handle_is_lost() {
    let _arena = UiArenaFixture::new();
    let original = ui_list([UiValue::Text(ui_text("retained"))]);
    let handle = original.handle.unwrap();
    let alias = original.credited_clone().expect("credited alias slot");
    drop(original);
    assert_eq!(alias.cursor().next(), Some(UiValue::Text(ui_text("retained"))));
    drop(alias);
    while !close_ui_value_page_one() {}
    assert!(with_ui_value_arena(|arena| arena.collection(handle).is_none()));
}

/// 🛡️ Only the original registered Source recovers its poisoned borrow.
#[test]
fn poisoned_arena_lock_recovers_without_losing_fixed_authority() {
    let mut arena = UiArenaFixture::new();
    let _ = std::panic::catch_unwind(|| {
        let _guard = ui_value_arena_registry().borrow_blocking().expect("unpoisoned fixture entry");
        panic!("poison fixed arena");
    });
    assert!(ui_value_arena_registry().borrow().is_err());
    arena.recover();
    let list = ui_list([UiValue::Bool(true)]);
    assert_eq!(list.cursor().next(), Some(UiValue::Bool(true)));
    assert!(ui_value_arena_registry().borrow().is_ok());
}

#[test]
fn arena_initialization_is_a_fixed_control_and_page_taxonomy() {
    let started = std::time::Instant::now();
    let arena = UiValueArena::default();
    assert_eq!(arena.free_page_count, UI_VALUE_AGGREGATE_ITEMS);
    assert_eq!(arena.free_collection_count, UI_VALUE_ADMISSION_SLOTS);
    assert!(started.elapsed() < std::time::Duration::from_millis(8));
    eprintln!(
        "arena pages={UI_VALUE_AGGREGATE_ITEMS} page-bytes={} collections={UI_VALUE_ADMISSION_SLOTS} collection-bytes={} aggregate-bytes={UI_VALUE_AGGREGATE_BYTES} backing-bytes={} elapsed-ms={}",
        size_of::<UiPageSlot>(),
        size_of::<UiCollectionSlot>(),
        resident_static_backing_bytes(),
        started.elapsed().as_millis()
    );
}

#[test]
fn ui_text_clipped_keeps_short_values_and_marks_long_ones_on_a_char_boundary() {
    assert_eq!(UiText::clipped("set-count value=1").as_str(), "set-count value=1");
    let exact = "x".repeat(UI_TEXT_MAX_BYTES);
    assert_eq!(UiText::clipped(&exact).as_str(), exact);
    let long = "é".repeat(UI_TEXT_MAX_BYTES);
    let clipped = UiText::clipped(&long);
    assert!(clipped.len() <= UI_TEXT_MAX_BYTES);
    assert!(clipped.as_str().ends_with(UI_TEXT_CLIP_MARK));
    assert_eq!(clipped.len(), UI_TEXT_MAX_BYTES - UI_TEXT_CLIP_MARK.len() - 1 + UI_TEXT_CLIP_MARK.len());
    assert!(clipped.as_str().trim_end_matches(UI_TEXT_CLIP_MARK).chars().all(|c| c == 'é'));
}

/// 🔢️ A `UiValue::Number` serializes as its JSON text reads back — the shared `numbers` vectors of
/// `🌱️value/🧫️fixtures/🔣️json-projection/🔣️.json` (TypeScript pins their `json` column to `JSON.stringify`): an integer, a
/// non-finite and an in-range number write exactly that text; a float past it reads back as the same `f64`.
#[test]
fn a_ui_number_serializes_as_its_json_text() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../🌱️value/🧪️tests/🧫️fixtures/🔣️json-projection/🔣️.json")).expect("the shared json-projection vectors");
    for case in fixture["numbers"].as_array().expect("numbers") {
        let literal = case["literal"].as_str().expect("literal");
        let value: f64 = literal.parse().expect("an f64 literal");
        let text = serde_json::to_string(&UiValue::Number(value)).expect("a number serializes");
        match case["kind"].as_str().expect("kind") {
            "float" => assert_eq!(serde_json::from_str::<f64>(&text).expect("float text"), value, "{literal}: {text}"),
            _ => assert_eq!(text, case["json"].as_str().expect("json"), "{literal}"),
        }
        value_round_trips(UiValue::Number(if value.is_finite() { value } else { 0.0 }));
    }
}
