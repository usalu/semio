//! 🧪️ The actor publishes only the closed original text source selector.
use super::*;

#[test]
fn actor_text_selector_matches_neutral_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("text-source-selector.json")).unwrap();
    assert_eq!(text_draft_target(42, &[0xab; 32]), [ORIGINAL_TEXT_DRAFT_TAG, 42, 0xabababababababab, 0xabababababababab, 0xabababababababab, 0xabababababababab, 0, 0]);
    for row in law["cases"].as_array().unwrap() {
        let mut target = [0; 8];
        target[0] = u64::from_le_bytes(row["tag"].as_str().unwrap().as_bytes().try_into().unwrap());
        target[1] = law["publicationRevision"].as_str().unwrap().parse().unwrap();
        target[2..6].fill(u64::from_le_bytes([law["digestByte"].as_u64().unwrap() as u8; 8]));
        target[6] = row["reserved"].as_u64().unwrap();
        let actual = text_source_selector(target, row["action"].as_str().unwrap());
        match row["result"].as_str().unwrap() {
            "file" => assert!(matches!(actual, Ok(None))),
            "refused" => assert!(actual.is_err()),
            "draft" => {
                let source = actual.unwrap().unwrap();
                assert_eq!(source.get("kind"), Some(&DslValue::String("text-draft".into())));
                assert_eq!(source.get("publicationRevision"), Some(&DslValue::String("42".into())));
                assert_eq!(source.get("destinationDigest"), Some(&DslValue::String("ab".repeat(32))));
            }
            _ => panic!("unknown case"),
        }
    }
}

#[test]
fn original_media_wire_preserves_signed_and_local_instance_ids() {
    use crate::original_media::ORIGINAL_MEDIA_COMMAND_KIND;
    use crate::original_media::issue::decode_picker_effect;
    use semio_framework::kernel::{Effect, RequestId};

    let law: serde_json::Value = serde_json::from_str(include_str!("text-source-selector.json")).unwrap();
    for row in law["loans"].as_array().unwrap() {
        let operation = row["operation"].as_str().unwrap();
        let generation = row["generation"].as_str().unwrap();
        let revision = row["revision"].as_str().unwrap();
        let document = row["document"].as_str().unwrap();
        let instance = u32::try_from(row["instance"].as_u64().unwrap()).unwrap();
        let control = DecodedLoan::read(operation, generation, instance, document, revision).unwrap();
        let live = control.as_loan();
        let target = text_draft_target(u64::from_be_bytes(live.base_revision[..8].try_into().unwrap()), &[0xab; 32]);
        let mut payload = b"OMI1".to_vec();
        payload.extend(live.operation_id.to_le_bytes());
        payload.extend(live.generation.to_le_bytes());
        payload.extend(instance.to_le_bytes());
        payload.push(ORIGINAL_MEDIA_COMMAND_KIND);
        payload.extend(8192u32.to_le_bytes());
        payload.extend(live.base_revision);
        for word in target {
            payload.extend(word.to_le_bytes());
        }
        payload.extend(u16::try_from(document.len()).unwrap().to_le_bytes());
        payload.extend(document.as_bytes());
        let effect = Effect::RequestFileOpen {
            req: RequestId(1), accept: String::new(), read_as: None, import_action: ORIGINAL_TEXT_DRAFT_ACTION.into(),
            multiple: false, args: Some(DslValue::object([("semio:original-media-issue".into(), DslValue::Bytes(payload))])),
            max_file_bytes: Some(8192),
        };
        let issued = decode_picker_effect(&effect).unwrap();
        assert_eq!(issued.loan(), live);
        assert_eq!(issued.target(), target);
        assert_eq!(live.instance_id, instance);

        let mut recipient = None;
        let mut wallet = semio_framework_value::retained_clone::AuthoringWallet::new(Default::default(), 1);
        let turn = wallet.run(Default::default(), 1, |effect| {
            use crate::original_media::{bridge::OriginalMediaCommandBinding, command_owner::OriginalMediaCommand};
            let binding = OriginalMediaCommandBinding { loan: live, owner: u64::from(instance), seq: 1, kind: ORIGINAL_MEDIA_COMMAND_KIND, declared: 8192 };
            let result = OriginalMediaCommand::<RawMediaTarget, 8192>::admit(&binding, live, target, 8192, &mut recipient, effect);
            assert_eq!(result.unwrap(), Default::default());
            assert!(recipient.is_none());
            let wrong = OriginalMediaCommandBinding { owner: binding.owner ^ 1, ..binding };
            assert!(OriginalMediaCommand::<RawMediaTarget, 8192>::admit(&wrong, live, target, 8192, &mut recipient, effect).is_err());
        }).unwrap().unwrap();
        assert_eq!(turn.performed, 0);
    }
}
