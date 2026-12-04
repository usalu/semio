//! 🧪️ Checks bounded JSON frames against the owned cursor and an independent JSON parser.

use crate::{parse_bounded_buffer, JsonBufferBounds};
use semio_framework_pack_json::{parse, to_string, JsonMemberPolicy};

#[test]
fn buffered_records_match_the_existing_cursor_and_serde_json() {
    let source = include_str!("../../../../🎒️pack/🔤️json/🧪️tests/🔬️parse-differential/🔣️.json");
    let corpus: serde_json::Value = serde_json::from_str(source).unwrap();
    let bounds = JsonBufferBounds::for_bytes(4096);
    for trial in corpus["valid"].as_array().unwrap() {
        let text = trial.as_str().unwrap();
        let buffered = parse_bounded_buffer(text,bounds,&||false).unwrap();
        assert_eq!(buffered,parse(text,JsonMemberPolicy::Reject).unwrap(),"{text:?}");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&to_string(&buffered)).unwrap(),
            serde_json::from_str::<serde_json::Value>(text).unwrap(),"{text:?}");
    }
    for trial in corpus["invalid"].as_array().unwrap() {
        let text = trial.as_str().unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(text).is_err());
        assert!(parse_bounded_buffer(text,bounds,&||false).is_err(),"{text:?}");
    }
}

#[test]
fn buffered_record_refuses_escaped_duplicate_keys_and_stops_at_each_bound() {
    let bounds = JsonBufferBounds { maximum_bytes: 24, maximum_depth: 2, maximum_entries: 2 };
    assert!(parse_bounded_buffer(r#"{"a":1,"\u0061":2}"#, bounds, &|| false).is_err());
    assert!(parse_bounded_buffer("[[[]]]", bounds, &|| false).is_err());
    assert!(parse_bounded_buffer("[1,2,3]", bounds, &|| false).is_err());
    assert!(parse_bounded_buffer("[1,2]                   ", bounds, &|| false).is_ok());
    assert!(parse_bounded_buffer("[1,2]                    ", bounds, &|| false).is_err());
    let polls = std::cell::Cell::new(0);
    let stop = || { polls.set(polls.get() + 1); polls.get() == 5 };
    assert!(parse_bounded_buffer("[1,2]", bounds, &stop).is_err());
    assert_eq!(polls.get(), 5);
}

