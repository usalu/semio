#[test]
    fn bundle_identity_matches_catalogue_fixture() {
        let mut original_caller=semio_plugin::app::OriginalFixtureCaller::admit().expect("original extension fixture caller");let mut cx=original_caller.context();
        let fixture = semio_framework_pack_json::parse(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut bundle = bundle();
        assert_eq!(Some(bundle.manifest.extension_id.as_str()), fixture.get("logic").and_then(|entry| entry.get("pluginId")).and_then(semio_framework_pack_json::Value::as_str));
        assert_eq!(bundle.manifest.topic_contributions.len(), 1);
        for contribution in &bundle.manifest.topic_contributions {
            let manifest = contribution.payload.get("manifestJson").and_then(|value| value.as_str()).expect("the topic carries the manifest");
            let manifest = semio_framework_pack_json::parse(manifest, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            assert_eq!(manifest.get("id").and_then(semio_framework_pack_json::Value::as_str), fixture.get("logic").and_then(|entry| entry.get("flowId")).and_then(semio_framework_pack_json::Value::as_str));
        }
        bundle.dispose_cold(&mut cx).unwrap();

        let fuel=cx.fuel_remaining();drop(cx);original_caller.retire(fuel).expect("original extension fixture source close");
    }
