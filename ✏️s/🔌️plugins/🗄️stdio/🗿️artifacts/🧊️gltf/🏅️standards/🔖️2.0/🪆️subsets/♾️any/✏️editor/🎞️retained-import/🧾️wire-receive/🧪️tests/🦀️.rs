//! 🧪️ Borrowed glTF wire bytes reach the typed original owner and release through its initiating context.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;

const LIMITS: JsonReadLimits = JsonReadLimits {
    maximum_bytes: 4096,
    maximum_allocation_bytes: 1 << 20,
    maximum_depth: 64,
    maximum_items: 4096,
};

#[test]
fn original_gltf_wire_parses_and_drains_each_cancellation_prefix() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("wire.json")).unwrap();
    for accepted in [true, false] {
        let cases = corpus[if accepted { "valid" } else { "invalid" }].as_array().unwrap();
        for case in cases {
            let input = case.as_str().unwrap();
            let oracle = semio_framework_pack_json::from_json_str::<GltfDocument>(
                input,
                semio_framework_pack_json::JsonMemberPolicy::Reject,
            );
            assert_eq!(oracle.is_ok(), accepted);
            let cuts = corpus["cancelAfterTurns"].as_array().unwrap().iter()
                .map(|value| Some(value.as_u64().unwrap() as usize)).chain([None]);
            for cut in cuts {
                let mut caller = OriginalWorkFixture::new();
                let mut receiver = WireReceive::<GltfDocument>::new(LIMITS);
                let grant = OriginalWorkFixture::stock();
                let mut failed = false;
                for turn in 0..100_000 {
                    if cut == Some(turn) || receiver.output().is_some() || failed {
                        break;
                    }
                    if let Err(error) = caller.work_turn(grant, 4096, |cx| receiver.advance(input.as_bytes(), cx)) {
                        failed = true;
                        caller.retire_owned(error, grant);
                    }
                    assert!(turn < 99_999, "original JSON did not settle");
                }
                if cut.is_none() {
                    assert_eq!(failed, !accepted);
                    assert_eq!(receiver.output(), oracle.as_ref().ok());
                }
                caller.cancel().cancel_now();
                for turn in 0..100_000 {
                    if receiver.terminal_is_empty() {
                        break;
                    }
                    caller.turn(grant, |cx| {
                        receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?;
                        receiver.close(cx)?;
                        Ok(())
                    }).unwrap();
                    assert!(turn < 99_999, "original JSON did not retire");
                }
                assert!(receiver.output().is_none());
                caller.finish();
            }
        }
    }
}

#[test]
fn an_unconfirmed_typed_candidate_is_never_exposed(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap();let document:GltfDocument=semio_framework_pack_json::from_json_str(input,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);receiver.output=ControlledRetirement::retain(document);assert!(receiver.output().is_none());let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();assert!(caller.work_turn(grant,4096,|cx|{receiver.advance(input.as_bytes(),cx)?;Ok(())}).is_err());assert!(receiver.output().is_none());for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());caller.finish();
}

#[test]
fn confirmed_document_survives_funded_wire_release(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap().to_owned();let oracle:GltfDocument=semio_framework_pack_json::from_json_str(&input,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);for _ in 0..100000{if receiver.output().is_some(){break}caller.work_turn(grant,4096,|cx|{receiver.advance(input.as_bytes(),cx)?;Ok(())}).unwrap()}assert_eq!(receiver.output(),Some(&oracle));assert!(!receiver.wire_released());assert!(receiver.release_proof().is_none());let mut denied=grant;denied.maximum_items=0;caller.turn(denied,|cx|{assert!(!receiver.finish_wire(cx)?);Ok(())}).unwrap();assert!(!receiver.wire_released());assert_eq!(receiver.output(),Some(&oracle));for _ in 0..100000{if receiver.wire_released(){break}caller.turn(grant,|cx|{receiver.wire_close_demands(cx.retained_grant().maximum_copy_bytes)?;receiver.finish_wire(cx)?;Ok(())}).unwrap()}assert!(receiver.wire_released());assert!(receiver.release_proof().is_some());drop(input);assert_eq!(receiver.output(),Some(&oracle));caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap();assert!(receiver.output().is_none());for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());caller.finish();
}

#[test]
fn cancelling_full_close_hides_the_unpublished_document(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("wire.json")).unwrap();let input=fixture["valid"][0].as_str().unwrap();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut receiver=WireReceive::<GltfDocument>::new(LIMITS);for _ in 0..100000{if receiver.output().is_some(){break}caller.work_turn(grant,4096,|cx|{receiver.advance(input.as_bytes(),cx)?;Ok(())}).unwrap()}assert!(receiver.output().is_some());caller.cancel().cancel_now();let mut denied=grant;denied.maximum_items=0;caller.turn(denied,|cx|{receiver.close(cx)?;Ok(())}).unwrap();assert!(receiver.output().is_none());for _ in 0..100000{if receiver.terminal_is_empty(){break}caller.turn(grant,|cx|{receiver.close(cx)?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());caller.finish();
}
