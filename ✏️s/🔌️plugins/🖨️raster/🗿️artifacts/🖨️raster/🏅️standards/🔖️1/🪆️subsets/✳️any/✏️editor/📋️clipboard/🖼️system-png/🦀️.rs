//! 🖼️ Validates the explicit system PNG clipboard envelope before allocation.
use semio_framework_value::{DslValue, ValueError, ValueRefusalKind};

pub const CLIPBOARD_PNG_SCHEMA: &str = "semio.clipboard.png.v1";
pub const CLIPBOARD_PNG_MAX_BYTES: usize = (semio_framework::kernel::CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES - semio_framework::kernel::CLIPBOARD_METADATA_MAX_WIRE_BYTES) / 5;

pub fn decoded_base64_length(text: &str) -> Option<usize> {
    if text.len() % 4 != 0 { return None; }
    let padding = usize::from(text.ends_with("=")) + usize::from(text.ends_with("=="));
    text.len().checked_div(4)?.checked_mul(3)?.checked_sub(padding)
}

pub fn png_input_length(value: &DslValue) -> Option<usize> {
    match value {
        DslValue::Bytes(bytes) => Some(bytes.len()),
        DslValue::String(text) => decoded_base64_length(text),
        DslValue::Array(bytes) => Some(bytes.len()),
        _ => None,
    }
}

pub fn validate(fragment: &DslValue, maximum: usize) -> Result<&DslValue, ValueError> {
    let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "raster.clipboard.item-invalid");
    if fragment.get("schema").and_then(DslValue::as_str) != Some(CLIPBOARD_PNG_SCHEMA)
        || fragment.get("mediaType").and_then(|value| value.get("class")).and_then(DslValue::as_str) != Some("twoD")
        || fragment.get("mediaType").and_then(|value| value.get("form")).and_then(DslValue::as_str) != Some("raster")
        || fragment.get("dslText").and_then(DslValue::as_str) != Some("")
        || fragment.get("sourceApp").and_then(DslValue::as_str) != Some("system-clipboard")
        || fragment.get("label").and_then(DslValue::as_str) != Some("")
    { return Err(invalid()); }
    let bytes = fragment.get("packBytes").ok_or_else(invalid)?;
    if png_input_length(bytes).is_none_or(|length| !(8..=maximum).contains(&length)) { return Err(invalid()); }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_png_envelope_checks_schema_media_and_bound_before_allocation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🖼️system-png.json")).unwrap();
        let mut fragment = fixture["valid"]["fragment"].clone();
        let bytes: Vec<u8> = serde_json::from_value(fragment["packBytes"].clone()).unwrap();
        fragment["packBytes"] = serde_json::Value::String(semio_framework_value::bytes::encode_base64(&bytes));
        let value = DslValue::from(&fragment);
        assert_eq!(super::png_input_length(validate(&value, 1_258_291).unwrap()), Some(112));
        assert!(validate(&value, 111).is_err());
        for case in fixture["refusals"].as_array().unwrap().iter().filter(|case| !matches!(case["id"].as_str(), Some("non-byte" | "truncated"))) {
            let mut changed = fragment.clone();
            for (key, value) in case["changes"].as_object().unwrap() { changed[key] = value.clone(); }
            assert!(validate(&DslValue::from(&changed), 1_258_291).is_err(), "{}", case["id"]);
        }
        let mut binary = DslValue::from(&fragment);
        let DslValue::Object(fields) = &mut binary else { unreachable!() };
        fields.iter_mut().find(|(key, _)| key == "packBytes").unwrap().1 = DslValue::Bytes(bytes);
        assert_eq!(super::png_input_length(validate(&binary, 1_258_291).unwrap()), Some(112));
        assert!(validate(&binary, 111).is_err());
        fragment["packBytes"] = serde_json::json!([137,80,78,71,13,10,26,10]);
        assert_eq!(super::png_input_length(validate(&DslValue::from(&fragment), 1_258_291).unwrap()), Some(8));
        assert!(validate(&DslValue::from(&fragment), 7).is_err());
    }

    #[test]
    fn compact_wire_length_is_checked_before_decode() {
        assert_eq!(decoded_base64_length("iVBORw0KGgo="), Some(8));
        assert_eq!(decoded_base64_length("iVBORw0KGg=="), Some(7));
        assert_eq!(decoded_base64_length(&"A".repeat(19_652)), Some(14_739));
        assert_eq!(decoded_base64_length("iVBORw0KGgo"), None);
    }
}
