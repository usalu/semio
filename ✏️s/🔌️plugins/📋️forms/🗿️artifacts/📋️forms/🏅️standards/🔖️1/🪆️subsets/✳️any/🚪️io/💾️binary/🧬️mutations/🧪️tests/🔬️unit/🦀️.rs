use crate::standards::v1::subsets::any::io::binary::mutations::*;

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let operation = FormMutation::ChangeFormTitle(crate::mutations::change_form_title::mutation::ChangeFormTitle { new_title: Some("Renamed".into()), expected: None });
    semio_os_store_test_support::assert_op_text_binary_equivalence(&operation);
    let bytes = encode_op(&operation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), operation);
}

/// 🧱️ Lifts one neutral tagged value of the shared fixture into the intrinsic value.
fn primitive(value: &serde_json::Value) -> semio_framework_value::DslValue {
    use semio_framework_value::DslValue;
    let text = |key: &str| value[key].as_str().unwrap().to_string();
    match value["kind"].as_str().unwrap() {
        "null" => DslValue::Null,
        "boolean" => DslValue::Bool(value["value"].as_bool().unwrap()),
        "unsigned" => DslValue::uint(text("value").parse().unwrap()),
        "signed" => DslValue::int(text("value").parse().unwrap()),
        "float" => DslValue::float(f64::from_bits(u64::from_str_radix(&text("bits"), 16).unwrap())),
        "text" => DslValue::String(text("value")),
        "bytes" => DslValue::Bytes(value["octets"].as_array().unwrap().iter().map(|octet| u8::try_from(octet.as_u64().unwrap()).unwrap()).collect()),
        "array" => DslValue::Array(value["items"].as_array().unwrap().iter().map(primitive).collect()),
        "object" => DslValue::Object(value["members"].as_array().unwrap().iter().map(|member| (member["name"].as_str().unwrap().to_string(), primitive(&member["value"]))).collect()),
        other => panic!("neutral variant {other}"),
    }
}

/// 🧫️ The shared operation bytes with the operation each neutral payload names.
fn shared_cases() -> Vec<(Vec<u8>, FormMutation)> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    fixture["cases"].as_array().unwrap().iter().map(|case| {
        let hex = case["hex"].as_str().unwrap();
        let bytes = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
        let semio_framework_value::DslValue::Object(payload) = primitive(&case["payload"]) else { panic!("payload record") };
        let mut entries = vec![("mutation".to_string(), semio_framework_value::DslValue::String(case["mutation"].as_str().unwrap().into()))];
        entries.extend(payload);
        (bytes, <FormMutation as semio_framework_value::FromValue>::from_value(semio_framework_value::DslValue::Object(entries)).expect("neutral operation"))
    }).collect()
}

#[semio_framework_async_macros::async_test]
async fn shared_operation_bytes_are_identical_in_both_implementations() {
    let cases = shared_cases();
    assert_eq!(cases.iter().map(|(bytes, _)| bytes[1]).collect::<std::collections::BTreeSet<_>>().len(), 15);
    for (bytes, operation) in &cases {
        assert_eq!(&encode_op(operation).expect("encode"), bytes);
        assert_eq!(&decode_op(bytes).expect("decode"), operation);
        semio_framework_dsl::verify_protocol_source(COMPONENT_PROTOCOL_SEMIO, bytes).expect("described bytes");
    }
}

#[semio_framework_async_macros::async_test]
async fn truncated_or_corrupt_operation_bytes_are_refused() {
    for (bytes, _) in shared_cases() {
        for length in 0..bytes.len() {
            assert!(decode_op(&bytes[..length]).is_err());
        }
        assert!(decode_op(&[bytes.as_slice(), &[0]].concat()).is_err());
        assert!(decode_op(&[&[2], &bytes[1..]].concat()).is_err());
        assert!(decode_op(&[&[1, 15], &bytes[2..]].concat()).is_err());
        for at in (0..bytes.len()).step_by((bytes.len() / 64).max(1)) {
            let mut corrupt = bytes.clone();
            corrupt[at] ^= 0xff;
            if let Ok(operation) = decode_op(&corrupt) {
                assert_eq!(encode_op(&operation).expect("encode"), corrupt);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn operations_nested_past_the_wire_depth_are_refused_without_a_panic() {
    let mut condition = crate::playbook::PlaybookExpr::Const { value: semio_framework_value::DslValue::Null };
    for _ in 0..80 {
        condition = crate::playbook::PlaybookExpr::Truthy { expr: Box::new(condition) };
    }
    let operation = FormMutation::ChangeStepCondition(crate::mutations::change_step_condition::mutation::ChangeStepCondition { id: "s1".into(), new_condition: Some(condition), expected: None });
    assert!(encode_op(&operation).is_err());
}

#[semio_framework_async_macros::async_test]
async fn diffs_of_every_shared_operation_round_trip_through_diff_bytes() {
    use protocol::{ColdMutation as _, Mutation as _};
    use semio_os_kernel::DiffBinary;
    let cases = shared_cases();
    let empty = crate::FormsSnapshot::default();
    let base = protocol::apply_diff_cold(cases[0].1.diff(&empty).diff(), &empty).expect("shared step applies");
    for (_, operation) in cases {
        let outcome = operation.diff(&base);
        let diff = outcome.diff();
        let bytes = diff.encode_diff().expect("encode diff");
        assert_eq!(&crate::FormsDiff::decode_diff(&bytes).expect("decode diff"), diff);
        assert!(crate::FormsDiff::decode_diff(&bytes[..bytes.len() - 1]).is_err());
        semio_framework_dsl::verify_protocol_source(crate::standards::v1::subsets::any::io::binary::diff::COMPONENT_PROTOCOL_SEMIO, &bytes).expect("described diff bytes");
    }
}
