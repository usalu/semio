use super::*;

#[test]
fn shared_text_families_round_trip_the_catalog_fixture() {
    use semio_framework_value::{FromValue, ToValue};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/text-preview.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let family = row["family"].as_str().unwrap();
        let selected = DrawingTextFamily::parse(family).unwrap();
        assert_eq!(selected.as_str(), family);
        assert_eq!(DrawingTextFamily::from_value(selected.to_value()).unwrap(), selected);
    }
    assert!(DrawingTextFamily::parse("").is_none());
    assert!(DrawingTextFamily::parse("Unknown").is_none());
    let mut callback = |_| true;
    let mut encode = semio_framework_value::NativeEncodeControl::new(0, &mut callback);
    assert!(DrawingTextFamily::Anta.to_value_controlled(&mut encode).is_err());
    let mut callback = |_| true;
    let mut encode = semio_framework_value::NativeEncodeControl::new(64, &mut callback);
    let value = DrawingTextFamily::KellySlab.to_value_controlled(&mut encode).unwrap();
    let mut callback = |_| true;
    let mut decode = semio_framework_value::NativeDecodeControl::new(0, &mut callback);
    assert_eq!(DrawingTextFamily::from_value_controlled(&value, &mut decode).unwrap(), DrawingTextFamily::KellySlab);
}

#[test]
fn shared_text_layout_controlled_codec_matches_json_fixture() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/text-preview.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let value = DslValue::from(row);
        let mut callback = |_| true;
        let mut decode = semio_framework_value::NativeDecodeControl::new(65536, &mut callback);
        let layout = DrawingTextLayout::from_value_controlled(&value, &mut decode).unwrap();
        assert_eq!(DrawingTextAffine::from_value(layout.transform.to_value()).unwrap(), layout.transform);
        let mut callback = |_| true;
        let mut limited_decode = semio_framework_value::NativeDecodeControl::new(0, &mut callback);
        assert!(DrawingTextLayout::from_value_controlled(&value, &mut limited_decode).is_err());
        let mut cancelled = |_| false;
        let mut cancelled_decode = semio_framework_value::NativeDecodeControl::new(65536, &mut cancelled);
        assert!(DrawingTextLayout::from_value_controlled(&value, &mut cancelled_decode).is_err());
        let mut callback = |_| true;
        let mut encode = semio_framework_value::NativeEncodeControl::new(65536, &mut callback);
        let encoded = layout.to_value_controlled(&mut encode).unwrap();
        let oracle = serde_json::Value::from(&encoded);
        for key in ["content", "family"] { assert_eq!(oracle[key], row[key]); }
        for key in ["x", "y", "size"] { assert_eq!(oracle[key].as_f64(), row[key].as_f64()); }
        for (actual, expected) in oracle["transform"].as_array().unwrap().iter().zip(row["transform"].as_array().unwrap()) { assert_eq!(actual.as_f64(), expected.as_f64()); }
        let mut callback = |_| true;
        let mut limited = semio_framework_value::NativeEncodeControl::new(0, &mut callback);
        assert!(layout.to_value_controlled(&mut limited).is_err());
    }
}

#[test]
fn paged_text_extent_preserves_neutral_line_and_unicode_semantics() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let text = row["content"].as_str().unwrap();
        let size = row["size"].as_f64().unwrap();
        let expected: [f64; 2] = serde_json::from_value(row["extent"].clone()).unwrap();
        let paged = semio_framework_value::paged::PagedUtf8::<{usize::MAX}>::try_from_str(text).unwrap();
        assert_eq!(drawing_text_fallback_extent(text, size), expected);
        assert_eq!(drawing_text_fallback_extent(&paged, size), expected);
    }
    for row in corpus["chunkCases"].as_array().unwrap() {
        let text = format!("{}{}", row["prefix"].as_str().unwrap().repeat(row["prefixRepeat"].as_u64().unwrap() as usize), row["suffix"].as_str().unwrap());
        let paged = semio_framework_value::paged::PagedUtf8::<{usize::MAX}>::try_from_str(&text).unwrap();
        assert_eq!(drawing_text_fallback_extent(&paged, row["size"].as_f64().unwrap()), serde_json::from_value::<[f64;2]>(row["extent"].clone()).unwrap());
    }
}

#[test]
fn shared_text_layout_rejects_invalid_preview_fields() {
    use semio_framework_value::{DslValue, FromValue};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/text-preview.json")).unwrap();
    let original = corpus["cases"][0].clone();
    let mut cases = Vec::new();
    let mut bad = original.clone(); bad["family"] = "Unknown".into(); cases.push(bad);
    let mut bad = original.clone(); bad["size"] = 0.into(); cases.push(bad);
    let mut bad = original.clone(); bad["transform"] = serde_json::json!([1, 0, 0, 1, 0]); cases.push(bad);
    let mut bad = original.clone(); bad.as_object_mut().unwrap().remove("content"); cases.push(bad);
    let mut bad = original; bad["extra"] = true.into(); cases.push(bad);
    for value in cases {
        let value = DslValue::from(&value);
        let mut callback = |_| true;
        let mut control = semio_framework_value::NativeDecodeControl::new(65536, &mut callback);
        assert!(DrawingTextLayout::from_value_controlled(&value, &mut control).is_err());
    }
}
