//! 🕳️ Native presence preserves a present JSON null separately from an absent field.

use super::GltfJson;
use semio_framework_value_native_owned::owned::{NativeMappedReceiver, NativeReceiveMap, tree::{NativeReceiveFactory, NativeValueSource}};

/// 🕳️ Receives present JSON directly into the real optional glTF field.
pub struct GltfJsonPresence;

impl NativeReceiveMap<GltfJson> for Option<GltfJson> {
    fn from_native(value: GltfJson) -> Self { Some(value) }
}

impl<I: NativeValueSource + ?Sized> NativeReceiveFactory<I, Option<GltfJson>> for GltfJsonPresence {
    type Receiver = NativeMappedReceiver<I, GltfJson, Option<GltfJson>>;
    fn receiver() -> Self::Receiver { NativeMappedReceiver::new() }
}

#[cfg(test)]
#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;

#[cfg(test)]
mod tests {
    use super::*;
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
                let mut bank = super::driver::bank();
                let original = super::driver::admit(&mut bank, DslValue::object(fields.clone()));
                let mut receiver = <super::super::GltfAsset as NativeReceive<DslValue>>::receiver();
                let result = super::driver::receive_cut(&mut receiver, original.borrow(), &mut bank, 512, cut).unwrap();
                if cut.is_none() {
                    let asset = result.expect("complete asset receive");
                    assert_eq!(asset.extras.is_some(), object.contains_key("extras"));
                    if let Some(value) = object.get("extras") {
                        assert_eq!(asset.extras, Some(if value.is_null() { GltfJson::Null } else { GltfJson::Bool(value.as_bool().unwrap()) }));
                    }
                    super::driver::retire(asset, &mut bank);
                } else { assert!(result.is_none()); }
                super::driver::close(&mut receiver, &mut bank, 512);
                assert!(receiver.terminal_is_empty());
                super::driver::close_source(original, &mut bank);
            }
        }
    }

}
