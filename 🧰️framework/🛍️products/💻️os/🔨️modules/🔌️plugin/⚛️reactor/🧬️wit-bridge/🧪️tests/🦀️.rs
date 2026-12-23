//! 🪢️ Unit tests of reactor-wit-bridge; the work package moves the tests of its sources here.

/// 📋️ The WIT clipboard payload retains Unicode, explicit bytes and optional field omission.
#[test]
fn clipboard_wit_payload_preserves_fragment() {
    use semio_framework::kernel::ClipboardFragment;
    use semio_framework_value::DslValue;
    use serde_json::Value;

    let cases: Vec<Value> = serde_json::from_str(include_str!("📋️wire-clipboard.json")).unwrap();
    for case in cases {
        let expected = &case["fragment"];
        let fragment: ClipboardFragment = serde_json::from_value(expected.clone()).unwrap();
        let actual = crate::wire_payload::pack_wit_field(&fragment);
        let wire_hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(Some(wire_hex.as_str()), case["wireHex"].as_str());
        assert_eq!(actual, crate::store::pack_rt::encode_wire_value(&DslValue::from(expected)));
        let decoded = crate::store::pack_rt::decode_wire_value(&actual).unwrap();
        assert_eq!(&Value::from(decoded), expected);
    }
}

/// 🪢️ Owned JSON conversion moves string storage and preserves nested value shape and wire bytes.
#[test]
fn clipboard_wit_payload_preserves_fragment_by_moving_owned_text() {
    use semio_framework_value::DslValue;
    use serde_json::Value;

    let source = serde_json::json!({"empty": null, "values": [true, -4, u64::MAX, 0.125, {"label": "Original α"}], "z": {"q": 1}});
    let reference = DslValue::from(&source);
    let pointer = source["values"][4]["label"].as_str().unwrap().as_ptr();
    let actual = DslValue::from(source);
    let DslValue::Array(values) = &actual["values"] else { panic!("expected intrinsic array") };
    assert_eq!(values[4]["label"].as_str().unwrap().as_ptr(), pointer);
    let decoded = Value::from(&actual);
    assert_eq!(decoded["values"][2].as_u64(), Some(u64::MAX));
    assert_eq!(crate::store::pack_rt::encode_owned_wire_value(actual), crate::store::pack_rt::encode_wire_value(&reference));
}

/// 🎚️ The bytes a browser host sends as `instance-open` quotas decode to the granted memory; the same number sent as a float refuses the whole schema.
#[test]
fn granted_memory_quota_decodes_from_the_browser_wire() {
    use semio_framework::kernel::QuotaSchema;

    let wire: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/⏱️trace/🧮️memory/🎚️grant/🧫️fixtures/🪢️wire.json")).unwrap();
    let decode = |field: &str| {
        let hex = wire[field].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
        <QuotaSchema as semio_framework_value::FromValue>::from_value(crate::store::pack_rt::decode_wire_value(&bytes).unwrap())
    };
    assert_eq!(decode("quotasHex").unwrap(), QuotaSchema { memory_bytes: wire["grantedBytes"].as_u64(), ..QuotaSchema::default() });
    assert!(decode("floatHex").is_err());
}
