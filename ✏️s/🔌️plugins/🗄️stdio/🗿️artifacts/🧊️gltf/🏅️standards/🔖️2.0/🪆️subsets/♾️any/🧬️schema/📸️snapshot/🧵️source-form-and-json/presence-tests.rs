
use semio_s_artifact_stdio_gltf_model_snapshot::standards::v2_0::subsets::any::schema::snapshot::{GltfAsset, GltfJson};
use semio_framework_value_native_owned::owned::NativeReceiveMap;
use semio_framework_value_native_owned::owned::NativeDefault;

#[test]
fn presence_matches_independent_json_object_lookup() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("presence.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let object = case["input"].as_object().unwrap();
        let expected = case["present"].as_bool().unwrap();
        assert_eq!(object.contains_key("extras"), expected);
        let actual = match object.get("extras") {
            None => <Option<GltfJson> as NativeDefault>::pure_default().unwrap(),
            Some(serde_json::Value::Null) => <Option<GltfJson> as NativeReceiveMap<GltfJson>>::from_native(GltfJson::Null),
            Some(serde_json::Value::Bool(value)) => <Option<GltfJson> as NativeReceiveMap<GltfJson>>::from_native(GltfJson::Bool(*value)),
            _ => panic!("unsupported fixture value"),
        };
        assert_eq!(actual.is_some(), expected);
        if expected {
            let expected_value = &case["value"];
            assert_eq!(actual, Some(if expected_value.is_null() { GltfJson::Null } else { GltfJson::Bool(expected_value.as_bool().unwrap()) }));
        }
    }
}

#[test]
fn asset_native_presence_matches_object_lookup_through_funded_receiving() {
    use semio_framework_value::{DslValue, NativeReceive, NativeReceiver};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("presence.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let object = case["input"].as_object().unwrap();
        let mut fields = vec![("version".to_owned(), DslValue::String("2.0".into()))];
        if let Some(value) = object.get("extras") {
            fields.push(("extras".to_owned(), if value.is_null() { DslValue::Null } else { DslValue::Bool(value.as_bool().unwrap()) }));
        }
        for cut in (0..12).map(Some).chain([None]) {
            let mut bank = crate::driver::bank();
            let original = crate::driver::admit(&mut bank, DslValue::object(fields.clone()));
            let mut receiver = <GltfAsset as NativeReceive<DslValue>>::receiver();
            let result = crate::driver::receive_cut(&mut receiver, original.borrow(), &mut bank, 512, cut).unwrap();
            if cut.is_none() {
                let asset = result.expect("complete asset receive");
                assert_eq!(asset.extras.is_some(), object.contains_key("extras"));
                if let Some(value) = object.get("extras") {
                    assert_eq!(asset.extras, Some(if value.is_null() { GltfJson::Null } else { GltfJson::Bool(value.as_bool().unwrap()) }));
                }
                crate::driver::retire(asset, &mut bank);
            } else { assert!(result.is_none()); }
            crate::driver::close(&mut receiver, &mut bank, 512);
            assert!(receiver.terminal_is_empty());
            crate::driver::close_source(original, &mut bank);
        }
    }
}

