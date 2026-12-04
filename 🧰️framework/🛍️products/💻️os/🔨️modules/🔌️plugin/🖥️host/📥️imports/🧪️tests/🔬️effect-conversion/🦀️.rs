use super::*;

#[semio_framework_async_macros::async_test]
async fn service_operation_preserves_its_exact_owner_action_and_payload() {
    let payload = semio_framework::DslValue::Object(vec![("jobId".into(), semio_framework::DslValue::String("job-alpha".into()))]);
    let effect = wit_effects::Effect::RequestServiceOperation(wit_effects::RequestServiceOperationEffect {
        owner: "alpha".into(), service_id: "alpha.document.compute".into(), action: "cancel".into(), payload: store::pack_rt::encode_wire_value(&payload),
    });
    let converted = wit_effect_to_kernel(effect).await.unwrap();
    assert_eq!(converted, semio_framework::kernel::Effect::RequestServiceOperation { owner: "alpha".into(), service_id: "alpha.document.compute".into(), action: "cancel".into(), payload });
}

#[semio_framework_async_macros::async_test]
async fn service_operation_rejects_a_malformed_payload() {
    let effect = wit_effects::Effect::RequestServiceOperation(wit_effects::RequestServiceOperationEffect {
        owner: "alpha".into(), service_id: "alpha.document.compute".into(), action: "cancel".into(), payload: vec![255],
    });
    assert!(wit_effect_to_kernel(effect).await.is_err());
}

/// 📋️ The one-way import accepts canonical clipboard Pack and rejects malformed or trailing bytes.
#[semio_framework_async_macros::async_test]
async fn clipboard_pack_fixture_is_exact_and_rejects_invalid_wire() {
    use semio_framework_value::{DslValue,FromValue};
    let fixture = include_str!("../../../../⚛️reactor/🧬️wit-bridge/🧪️tests/📋️wire-clipboard.json");
    let DslValue::Array(cases) = semio_framework_pack_json::from_json_str::<DslValue>(fixture, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap() else { panic!("clipboard cases must be an array") };
    for row in cases {
        let expected = semio_framework::kernel::ClipboardFragment::from_value(row.get("fragment").unwrap().clone()).unwrap();
        let hex = row.get("wireHex").unwrap().as_str().unwrap();
        let wire: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let effect = wit_effects::Effect::ClipboardWrite(wit_effects::ClipboardWriteEffect { fragment: wire.clone() });
        assert_eq!(wit_effect_to_kernel(effect).await.unwrap(), semio_framework::kernel::Effect::ClipboardWrite { fragment: expected });
        let mut bad_fragment = store::pack_rt::decode_wire_value(&wire).unwrap();
            if let semio_framework::DslValue::Object(fields) = &mut bad_fragment {
                fields.retain(|(key, _)| key != "packBytes");
                fields.push(("packBytes".into(), semio_framework::DslValue::Array(vec![semio_framework::DslValue::uint(256)])));
            } else { panic!("fixture fragment must be an object"); }
            let bad_wire = store::pack_rt::encode_wire_value(&bad_fragment);
            assert!(wit_effect_to_kernel(wit_effects::Effect::ClipboardWrite(wit_effects::ClipboardWriteEffect { fragment: bad_wire })).await.is_err());
            for nested in [false, true] {
                let mut duplicate = store::pack_rt::decode_wire_value(&wire).unwrap();
                let semio_framework::DslValue::Object(fields) = &mut duplicate else { panic!("fragment object") };
                if nested {
                    let media = &mut fields.iter_mut().find(|(key, _)| key == "mediaType").unwrap().1;
                    let semio_framework::DslValue::Object(fields) = media else { panic!("media object") };
                    let item = fields.iter().find(|(key, _)| key == "class").unwrap().clone();
                    fields.push(item);
                } else {
                    let item = fields.iter().find(|(key, _)| key == "schema").unwrap().clone();
                    fields.push(item);
                }
                let wire = store::pack_rt::encode_wire_value(&duplicate);
                assert!(wit_effect_to_kernel(wit_effects::Effect::ClipboardWrite(wit_effects::ClipboardWriteEffect { fragment: wire })).await.is_err());
            }
            let mut trailing = wire;
        trailing.push(0);
        assert!(wit_effect_to_kernel(wit_effects::Effect::ClipboardWrite(wit_effects::ClipboardWriteEffect { fragment: trailing })).await.is_err());
    }
    for wire in [vec![], vec![255], br#"{"schema":"s"}"#.to_vec(), store::pack_rt::encode_wire_value(&semio_framework::DslValue::Null), store::pack_rt::encode_wire_value(&semio_framework::DslValue::Object(vec![]))] {
        assert!(wit_effect_to_kernel(wit_effects::Effect::ClipboardWrite(wit_effects::ClipboardWriteEffect { fragment: wire })).await.is_err());
    }
}
