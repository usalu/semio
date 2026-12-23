#[test]
    fn bundle_identity_matches_catalogue_fixture() {
        let mut original_caller=semio_plugin::app::OriginalFixtureCaller::admit().expect("original extension fixture caller");let mut cx=original_caller.context();
        let fixture = semio_framework_pack_json::parse(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut bundle = bundle();
        assert_eq!(Some(bundle.manifest.extension_id.as_str()), fixture.get("draw").and_then(|entry| entry.get("pluginId")).and_then(semio_framework_pack_json::Value::as_str));
        assert_eq!(bundle.manifest.topic_contributions.len(), 1);
        let manifest = bundle.manifest.topic_contributions[0].payload.get("manifestJson").and_then(|value| value.as_str()).expect("the topic carries the manifest");
        let manifest = semio_framework_pack_json::parse(manifest, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(manifest.get("id").and_then(semio_framework_pack_json::Value::as_str), fixture.get("draw").and_then(|entry| entry.get("flowId")).and_then(semio_framework_pack_json::Value::as_str));
        bundle.dispose_cold(&mut cx).unwrap();

        let fuel=cx.fuel_remaining();drop(cx);original_caller.retire(fuel).expect("original extension fixture source close");
    }

    #[test]
    fn registered_text_capability_reads_real_draw_through_retained_wire() {
        use flow_extension_sdk::DrawingKernel;
        let _guard = super::KERNEL_TEST_LOCK.read().unwrap_or_else(|poisoned| poisoned.into_inner());
        let handle = flow_extension_sdk::with_drawing_kernel(|kernel| Ok(kernel.text(10.0, 20.0, "Grüße 東京 🐈", 14.0, flow_extension_sdk::DrawingFontFamily::NotoEmoji).unwrap())).unwrap();
        let request = format!(r#"{{"kind":"readText","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, handle.as_str());
        let mut caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
        let mut bundle = bundle(); let mut payload = None;
        for _ in 0..semio_plugin::app::OriginalFixtureCaller::maximum_turns() {
            let step = caller.host_turn(|cx| Ok::<_, semio_framework_job::OriginalTurnFailure>(bundle.invoke("readText", request.as_bytes(), cx))).unwrap().unwrap();
            assert!(step.refusal.is_none(), "text read refused: {:?}", step.refusal);
            if let Some(bytes) = step.payload { payload = Some(bytes); break; }
        }
        let value = pack::record::decode_value_record_body_exact(&payload.expect("text reply"), 1, &pack::record::DecodeOptions::default().limits).unwrap();
        let reply = semio_framework_pack_json::from_dsl_value(&value);
        assert_eq!(reply.get("kind").and_then(semio_framework_pack_json::Value::as_str), Some("readTextResult"));
        let text = reply.get("text").unwrap();
        assert_eq!(text.get("content").and_then(semio_framework_pack_json::Value::as_str), Some("Grüße 東京 🐈"));
        assert_eq!(text.get("family").and_then(semio_framework_pack_json::Value::as_str), Some("Noto Emoji"));
        bundle.begin_close();
        for _ in 0..semio_plugin::app::OriginalFixtureCaller::maximum_close_turns() {
            if bundle.terminal_is_empty() { break; }
            caller.host_turn(|cx| bundle.close_step(cx)).unwrap();
        }
        assert!(bundle.terminal_is_empty());
        caller.retire_host().unwrap();
    }

    #[test]
    fn registered_text_cancel_matches_binding_and_closes_before_ack() {
        use flow_extension_sdk::DrawingKernel;
        let _guard = super::KERNEL_TEST_LOCK.read().unwrap_or_else(|poisoned| poisoned.into_inner());
        let handle = flow_extension_sdk::with_drawing_kernel(|kernel| Ok(kernel.text(10.0, 20.0, "Grüße 東京 🐈", 14.0, flow_extension_sdk::DrawingFontFamily::NotoEmoji).unwrap())).unwrap();
        let read = format!(r#"{{"kind":"readText","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, handle.as_str());
        let cancel = format!(r#"{{"kind":"readTextCancel","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, handle.as_str());
        let mut read_caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
        let mut cancel_caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
        let mut bundle = bundle(); let mut stopped = false; let mut ack = None;
        let first = read_caller.host_turn(|cx| Ok::<_, semio_framework_job::OriginalTurnFailure>(bundle.invoke("readText", read.as_bytes(), cx))).unwrap().unwrap();
        assert!(first.refusal.is_none());
        for _ in 0..semio_plugin::app::OriginalFixtureCaller::maximum_turns() {
            if !stopped { let step = read_caller.host_turn(|cx| Ok::<_, semio_framework_job::OriginalTurnFailure>(bundle.invoke("readText", read.as_bytes(), cx))).unwrap().unwrap(); assert!(step.payload.is_none()); stopped = step.refusal.is_some(); }
            if ack.is_none() { let step = cancel_caller.host_turn(|cx| Ok::<_, semio_framework_job::OriginalTurnFailure>(bundle.invoke("readTextCancel", cancel.as_bytes(), cx))).unwrap().unwrap(); assert!(step.refusal.is_none(), "cancel refused: {:?}", step.refusal); ack = step.payload; }
            if stopped && ack.is_some() { break; }
        }
        assert!(stopped);
        let value = pack::record::decode_value_record_body_exact(&ack.expect("cancel acknowledgment"), 1, &pack::record::DecodeOptions::default().limits).unwrap();
        let reply = semio_framework_pack_json::from_dsl_value(&value);
        assert_eq!(reply.get("kind").and_then(semio_framework_pack_json::Value::as_str), Some("readTextCancelled"));
        assert_eq!(reply.get("handle").and_then(semio_framework_pack_json::Value::as_str), Some(handle.as_str()));
        assert_eq!(reply.get("generation").and_then(semio_framework_pack_json::Value::as_str), Some("10"));
        bundle.begin_close();
        for _ in 0..semio_plugin::app::OriginalFixtureCaller::maximum_close_turns() { if bundle.terminal_is_empty() { break; } cancel_caller.host_turn(|cx| bundle.close_step(cx)).unwrap(); }
        assert!(bundle.terminal_is_empty());
        read_caller.retire_host().unwrap(); cancel_caller.retire_host().unwrap();
    }
