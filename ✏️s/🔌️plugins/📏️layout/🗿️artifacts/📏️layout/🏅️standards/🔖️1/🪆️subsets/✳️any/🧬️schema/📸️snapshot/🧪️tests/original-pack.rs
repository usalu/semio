//! 🫴️ Layout Pack original receiver keeps admission under its real allocation grant.
use super::LayoutSnapshot;
use store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving;

#[test]
fn layout_original_pack_admission_refuses_an_unfunded_receiver() {
    let mut observer = |_| true;
    let native = semio_framework_value::NativeDecodeControl::new(1 << 20, &mut observer);
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
    assert!(LayoutSnapshot::original_pack_birth_demand().copy_bytes > 0);
    assert!(LayoutSnapshot::admit_original_pack(&[], protocol::PackLimits::default(), &native, grant).unwrap().is_none());
}

#[test]
fn layout_original_pack_receives_named_data_field() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkPoll};
    use semio_framework_value_dictionary::{QuestionDictionary, QuestionDictionaryEntry};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("original-pack.json")).unwrap();
    let expected = LayoutSnapshot { data_fields: Some(QuestionDictionary { entries: vec![QuestionDictionaryEntry { question_id: fixture["questionId"].as_str().unwrap().into(), value: semio_framework_value::DslValue::String(fixture["value"].as_str().unwrap().into()) }] }), ..crate::snapshot::empty_layout_snapshot() };
    let body = store::pack_rt::encode_document(&LayoutSnapshot::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id(crate::LAYOUT_DOCUMENT_SCHEMA, store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 128 };
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = LayoutSnapshot::admit_original_pack(&source, protocol::PackLimits::default(), &native, grant).unwrap().unwrap();
    let mut wallet = AuthoringWallet::new(grant, 1 << 30);
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let paid = wallet.run_invoked(grant, 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.is_ready());
    let mut output = None;
    owner.take_into(&mut output, grant).unwrap();
    assert_eq!(output.as_ref().unwrap().data_fields, expected.data_fields);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let paid = wallet.run_invoked(grant, 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.terminal_is_empty());
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if retirement.terminal_is_empty() { break; }
        let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        turn.result.unwrap();
    }
    assert!(retirement.terminal_is_empty());
}
