//#region 🧪️BorrowedMessageRecord
use crate::return_message::ReturnMessageCursor;
use crate::{Effect, MessageEndpoint};
use semio_framework_kernel_identity::PluginInstanceId;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}
fn unhex(value: &str) -> Vec<u8> {
    (0..value.len()).step_by(2).map(|offset| u8::from_str_radix(&value[offset..offset + 2], 16).unwrap()).collect()
}
fn endpoint(value: &serde_json::Value) -> MessageEndpoint {
    match value["kind"].as_str().unwrap() {
        "shell" => MessageEndpoint::Shell { instance: PluginInstanceId(value["instance"].as_str().unwrap().into()) },
        "pluginInstance" => MessageEndpoint::PluginInstance { id: PluginInstanceId(value["id"].as_str().unwrap().into()) },
        "backbone" => MessageEndpoint::Backbone { uri: value["uri"].as_str().unwrap().into() },
        "extension" => MessageEndpoint::Extension { id: value["id"].as_str().unwrap().into() },
        "topic" => MessageEndpoint::Topic { name: value["name"].as_str().unwrap().into() },
        _ => unreachable!(),
    }
}

fn encode(effect: &Effect, grant: usize) -> Vec<u8> {
    let mut cursor = ReturnMessageCursor::new(effect).unwrap();
    let mut result = Vec::new();
    for _ in 0..20_000 {
        let mut page = [73; 4096];
        let zero = cursor.write(&mut page, 0, grant);
        assert_eq!((zero.advanced_items, zero.written_bytes), (0, 0));
        assert_eq!(page, [73; 4096]);
        let zero = cursor.write(&mut page, 1, 0);
        assert_eq!((zero.advanced_items, zero.written_bytes), (0, 0));
        let step = cursor.write(&mut page, 1, grant);
        assert!(step.advanced_items <= 1 && step.written_bytes <= grant);
        assert!(page[step.written_bytes..].iter().all(|byte| *byte == 73));
        result.extend_from_slice(&page[..step.written_bytes]);
        if step.complete {
            return result;
        }
    }
    panic!("borrowed message cursor did not terminate");
}

#[test]
fn return_content_message_all_endpoints_match_independent_bytes_without_payload_parsing() {
    let fixture = fixture();
    for row in fixture["vectors"].as_array().unwrap() {
        let effect = Effect::SendMessage { target: endpoint(&row["endpoint"]), payload: unhex(fixture["payloadHex"].as_str().unwrap()) , origin: None };
        for grant in [1, 64, 4096] {
            assert_eq!(encode(&effect, grant), unhex(row["recordHex"].as_str().unwrap()));
        }
    }
    let common: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let effect = Effect::SendMessage { target: MessageEndpoint::Shell { instance: PluginInstanceId("7".into()) }, payload: unhex(common["invocation"]["appFrameHex"].as_str().unwrap()) , origin: None };
    assert_eq!(encode(&effect, 1), unhex(common["invocation"]["effectRecordHex"].as_str().unwrap()));
}

#[test]
fn return_content_message_large_payload_and_cancel_keep_original_source_allocation() {
    assert!(!std::mem::needs_drop::<ReturnMessageCursor<'_>>());
    assert!(size_of::<ReturnMessageCursor<'_>>() <= 256);
    let fixture = fixture();
    let length = fixture["largePayload"]["length"].as_u64().unwrap() as usize;
    let payload: Vec<_> = (0..length).map(|index| ((index * 37 + 11) % 256) as u8).collect();
    let pointer = payload.as_ptr();
    let effect = Effect::SendMessage { target: MessageEndpoint::Shell { instance: PluginInstanceId("7".into()) }, payload , origin: None };
    let mut expected = unhex(fixture["largePayload"]["prefixHex"].as_str().unwrap());
    if let Effect::SendMessage { payload, .. } = &effect {
        expected.extend_from_slice(payload);
    }
    for grant in [1, 64, 4096] {
        assert_eq!(encode(&effect, grant), expected);
    }
    for frontier in 0..8 {
        {
            let mut cursor = ReturnMessageCursor::new(&effect).unwrap();
            for _ in 0..frontier {
                let _ = cursor.write(&mut [0; 64], 1, 64);
            }
        }
        assert!(matches!(&effect, Effect::SendMessage { payload, .. } if payload.as_ptr() == pointer && payload.len() == length));
    }
}

#[test]
fn return_content_message_invalid_instance_and_wrong_effect_refuse_without_consuming_source() {
    for value in fixture()["invalidInstances"].as_array().unwrap() {
        let effect = Effect::SendMessage { target: MessageEndpoint::Shell { instance: PluginInstanceId(value.as_str().unwrap().into()) }, payload: vec![17, 19] , origin: None };
        assert!(ReturnMessageCursor::new(&effect).is_err());
        assert!(matches!(&effect, Effect::SendMessage { payload, .. } if payload == &[17, 19]));
    }
    assert!(ReturnMessageCursor::new(&Effect::RequestSync).is_err());
}
//#endregion 🧪️BorrowedMessageRecord

#[test]
fn backbone_origin_fixture_preserves_exact_decimal_identity_and_refuses_unextended_binary() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧬️backbone-origin.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let origin: Option<crate::BackboneEffectOrigin> = serde_json::from_value(row["origin"].clone()).unwrap();
        let effect = Effect::SendMessage {
            target: if let Some(uri) = row["target"]["backbone"]["uri"].as_str() { MessageEndpoint::Backbone { uri: uri.into() } } else { MessageEndpoint::Shell { instance: PluginInstanceId("1".into()) } },
            payload: row["payload"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect(),
            origin,
        };
        assert_eq!(serde_json::to_value(&effect).unwrap()["sendMessage"]["origin"], row["origin"]);
        assert_eq!(ReturnMessageCursor::new(&effect).is_err(), origin.is_some());
        let value = semio_framework_value::ToValue::to_value(&effect);
        assert_eq!(<Effect as semio_framework_value::FromValue>::from_value(value).unwrap(), effect);
    }
}

#[test]
fn backbone_origin_decimal_contract_matches_serde_value_and_native_receiving() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    use semio_framework_value::native_decoding::owned::tree::NativeScalarValue;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧬️backbone-origin.json")).unwrap();
    for value in fixture["validDecimals"].as_array().unwrap() {
        let text = value.as_str().unwrap();
        let source = serde_json::json!({"operation": text, "admissionGeneration": text});
        let origin: crate::BackboneEffectOrigin = serde_json::from_value(source.clone()).unwrap();
        assert_eq!(serde_json::to_value(origin).unwrap(), source);
        let value = origin.to_value();
        assert_eq!(crate::BackboneEffectOrigin::from_value(value.clone()).unwrap(), origin);
        assert_eq!(<crate::BackboneEffectOrigin as NativeScalarValue<DslValue>>::read(&value).unwrap(), origin);
    }
    for value in fixture["invalidDecimals"].as_array().unwrap() {
        let text = value.as_str().unwrap();
        assert!(serde_json::from_value::<crate::BackboneEffectOrigin>(serde_json::json!({"operation": text, "admissionGeneration": "1"})).is_err());
        let value = DslValue::object(vec![("operation".into(), DslValue::String(text.into())), ("admissionGeneration".into(), DslValue::String("1".into()))]);
        assert!(crate::BackboneEffectOrigin::from_value(value.clone()).is_err());
        assert!(<crate::BackboneEffectOrigin as NativeScalarValue<DslValue>>::read(&value).is_err());
    }
    assert!(serde_json::from_value::<crate::BackboneEffectOrigin>(serde_json::json!({"operation": 1, "admissionGeneration": "1"})).is_err());
    let numeric = DslValue::object(vec![("operation".into(), DslValue::Number(semio_framework_value::Number::UInt(1))), ("admissionGeneration".into(), DslValue::String("1".into()))]);
    assert!(crate::BackboneEffectOrigin::from_value(numeric.clone()).is_err());
    assert!(<crate::BackboneEffectOrigin as NativeScalarValue<DslValue>>::read(&numeric).is_err());
    assert!(serde_json::from_value::<crate::BackboneEffectOrigin>(serde_json::json!({"operation": "1", "admissionGeneration": "1", "extra": true})).is_err());
}
