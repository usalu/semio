use super::*;
use semio_framework_value::{DslValue, FromValue, ToValue};

#[test]
fn source_typography_matches_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("metadata.json")).unwrap();
    for row in fixture["strings"].as_array().unwrap() {
        let value = row["value"].as_str().unwrap();
        let valid = row["valid"].as_bool().unwrap();
        assert_eq!(DrawingNamedFamily::accepts(value), valid);
        assert_eq!(DrawingSourceTextSize::accepts_expression(value), valid);
    }
    for row in fixture["sizes"].as_array().unwrap() {
        let value = row["value"].as_f64().unwrap();
        assert_eq!(DrawingSourceTextSize::unitless(value).is_ok(), row["valid"].as_bool().unwrap());
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] { assert!(DrawingSourceTextSize::unitless(value).is_err()); }
    assert!(!DrawingNamedFamily::accepts(&"界".repeat(1366)));
}

#[test]
fn metadata_round_trips_with_controlled_codec() {
    let value = DslValue::from(serde_json::json!({"family":"Noto Sans, serif","size":"125%","transform":[1,2,3,4,5,6]}));
    let mut callback = |_| true;
    let mut decode = semio_framework_value::native_decoding::NativeDecodeControl::new(65536, &mut callback);
    let metadata = DrawingSourceTextMetadata::from_value_controlled(&value, &mut decode).unwrap();
    let mut callback = |_| true;
    let mut encode = semio_framework_value::native_encoding::NativeEncodeControl::new(65536, &mut callback);
    let encoded = metadata.to_value_controlled(&mut encode).unwrap();
    assert_eq!(serde_json::Value::from(&encoded), serde_json::Value::from(&value));
    assert!(DrawingSourceTextMetadata::from_value(DslValue::from(serde_json::json!({"extra":true}))).is_err());
}
