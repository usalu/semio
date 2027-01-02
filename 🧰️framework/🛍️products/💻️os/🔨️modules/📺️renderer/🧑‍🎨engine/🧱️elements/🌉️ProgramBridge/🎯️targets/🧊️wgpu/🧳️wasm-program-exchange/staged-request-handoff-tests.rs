//! 🧪️ Paid handoff retains the original request through denial, completion and cancellation.
use super::*;
use semio_framework_value::{AuthoringWallet, DslValue, FromValue, RetainedCloneGrant};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 1_048_576, maximum_release_bytes: 1_048_576, maximum_depth: 64 }
}
fn request() -> StagedFormRequest {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-pack.json")).unwrap();
    StagedFormRequest::from_value(DslValue::from(&fixture["cases"][0]["request"])).unwrap()
}
fn donor(bytes: &[u8]) -> OwnedProjectedPackWireReady<StagedRequestPack> {
    OwnedProjectedPackWireReady { source: StagedRequestPack::new(request()), wire: semio_framework_value::paged::PagedBytes::try_from_slice(bytes).unwrap() }
}

#[test]
fn neutral_paid_handoff_preserves_source_on_denial_completion_and_cancellation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-handoff.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = serde_json::from_value(row["bytes"].clone()).unwrap();
        for cancel in [false, true] {
            let mut original = Some(donor(&bytes));
            let source = original.as_ref().unwrap().source.request().clone();
            let capacity = original.as_ref().unwrap().wire.retained_bytes().allocated_bytes() + bytes.len();
            let mut slot = None;
            let mut wallet = AuthoringWallet::new(grant(), 1_000_000);
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
            let result = wallet.run(denied, 16, |effect| NativeStagedHandoff::admit(&mut original, &mut slot, bytes.len(), capacity, effect).unwrap()).unwrap().unwrap();
            assert!(result.output.is_none());
            assert_eq!(result.performed, 0);
            assert!(original.is_some() && slot.is_none());
            let invalid = wallet.run(grant(), 16, |effect| NativeStagedHandoff::admit(&mut original, &mut slot, bytes.len(), capacity - 1, effect)).unwrap().unwrap();
            assert!(invalid.output.is_err());
            assert!(original.is_some() && slot.is_none());
            let admitted = wallet.run(grant(), 16, |effect| NativeStagedHandoff::admit(&mut original, &mut slot, bytes.len(), capacity, effect).unwrap()).unwrap().unwrap();
            assert!(admitted.output.is_some());
            assert!(original.is_none());
            let mut owner = slot.take().unwrap();
            if cancel {
                wallet.run(grant(), 16, |effect| owner.advance(effect).unwrap()).unwrap().unwrap();
                owner.begin_close();
                let mut returned = None;
                wallet.run(grant(), 16, |effect| owner.return_source(&mut returned, effect).unwrap()).unwrap().unwrap();
                assert_eq!(returned, Some(source));
                for _ in 0..10_000 {
                    if owner.terminal_is_empty() { break; }
                    wallet.run(grant(), 64, |effect| owner.close_step(64, effect)).unwrap().unwrap();
                }
                assert!(owner.terminal_is_empty());
            } else {
                let mut ready = None;
                for _ in 0..10_000 {
                    wallet.run(grant(), 64, |effect| owner.advance(effect).unwrap()).unwrap().unwrap();
                    let result = wallet.run(grant(), 16, |effect| owner.take(effect).unwrap()).unwrap().unwrap();
                    if let Some((wire, _)) = result.output { ready = Some(wire); break; }
                }
                let wire = ready.expect("handoff did not finish");
                assert_eq!(wire.request(), &source);
                assert_eq!(wire.into_parts(), (source, bytes.clone()));
                assert!(owner.terminal_is_empty());
            }
        }
    }
}
