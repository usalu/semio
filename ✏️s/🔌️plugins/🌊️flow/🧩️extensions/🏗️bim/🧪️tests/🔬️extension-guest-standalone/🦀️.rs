#[test]
    fn bundle_identity_matches_catalogue_fixture() {
        let mut original_caller=semio_plugin::app::OriginalFixtureCaller::admit().expect("original extension fixture caller");
        let fixture = semio_framework_pack_json::parse(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut bundle = bundle();
        assert_eq!(Some(bundle.manifest.extension_id.as_str()), fixture.get("bim").and_then(|entry| entry.get("pluginId")).and_then(semio_framework_pack_json::Value::as_str));
        assert_eq!(bundle.manifest.topic_contributions.len(), 1);
        for contribution in &bundle.manifest.topic_contributions {
            let manifest = semio_framework_pack_json::parse(contribution.payload.get("manifestJson").and_then(|value| value.as_str()).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            assert_eq!(manifest.get("id").and_then(semio_framework_pack_json::Value::as_str), fixture.get("bim").and_then(|entry| entry.get("flowId")).and_then(semio_framework_pack_json::Value::as_str));
        }
        bundle.begin_close();
        for _ in 0..65_536 {
            if bundle.terminal_is_empty() {
                break;
            }
            original_caller.host_turn(|cx| cx.with_original_retirement(|cx| bundle.close_step(cx).map(|_| ()))).unwrap();
        }
        assert!(bundle.terminal_is_empty(), "the bundle kept owners");
        original_caller.retire_host().expect("original extension fixture source close");
    }
