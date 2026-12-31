use semio_s_artifact_stdio_gltf_model_snapshot::standards::v2_0::subsets::any::schema::snapshot::GltfJson;
use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
use semio_framework_value::{DslValue, NativeReceive, NativeReceiver};
use semio_framework_value_native_owned::owned::tree::bulk::NativeTreeValue;
use serde_json::Value;

#[test]
fn native_json_target_matches_the_existing_untagged_json_policy() {
    let fixture: Value = serde_json::from_str(include_str!("native-json.json")).unwrap();
    let expected: GltfJson = from_json_str(fixture["wire"].as_str().unwrap(), JsonMemberPolicy::Reject).unwrap();
    let DslValue::Number(number) = DslValue::float(fixture["scalar"].as_f64().unwrap()) else { panic!("number fixture") };
    let nested_keys = fixture["orderedKeys"][1].as_array().unwrap();
    let keys = fixture["orderedKeys"][0].as_array().unwrap();
    let nested = GltfJson::object(vec![
        (nested_keys[0].as_str().unwrap().into(), GltfJson::boolean(false)),
        (nested_keys[1].as_str().unwrap().into(), GltfJson::number(semio_framework_value::Number::UInt(0)).unwrap()),
    ]);
    let values = GltfJson::array(vec![
        GltfJson::boolean(true),
        GltfJson::number(number).unwrap(),
        GltfJson::text(fixture["text"].as_str().unwrap().into()),
        nested,
    ]);
    let native = GltfJson::object(vec![(keys[0].as_str().unwrap().into(), GltfJson::null()), (keys[1].as_str().unwrap().into(), values)]);
    assert_eq!(native, expected);
    assert!(!GltfJson::sorted_unique_objects());
    let receiver = <GltfJson as NativeReceive<DslValue>>::receiver();
    assert!(receiver.terminal_is_empty());
}
