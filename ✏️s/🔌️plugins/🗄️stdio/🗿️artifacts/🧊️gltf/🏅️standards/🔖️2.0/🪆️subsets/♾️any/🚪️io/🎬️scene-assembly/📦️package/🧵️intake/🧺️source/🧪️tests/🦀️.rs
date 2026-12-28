//! 🧪️ One original source issues exactly one paid exclusive permit.
use super::*;
use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
use semio_s_artifact_stdio_contract::testing::{original_grant, registered_job::Session};

#[test]
fn original_exclusive_source_rejects_foreign_or_unfunded_access() {
    let law: serde_json::Value = serde_json::from_str(include_str!("exclusive.json")).unwrap();
    let data: Vec<u8> = law["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let make = || Some(vec![(law["name"].as_str().unwrap().to_owned(), data.clone())]);
    let mut session = Session::new(Operation::new(OperationId(202), RevisionId(1), Generation(1), 5));
    session.caller.bind_source_epoch(law["epoch"].as_u64().unwrap());
    session.caller.retain_dispatch().unwrap();
    let mut first = StableSource::default(); let mut second = StableSource::default();
    let (mut original, mut other) = (make(), make()); let pointer = original.as_ref().unwrap()[0].1.as_ptr();
    for _ in 0..1024 {
        if first.ready() && second.ready() { break; }
        session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| {
            if !first.ready() { first.admit(&mut original, cx)?; }
            if !second.ready() { second.admit(&mut other, cx)?; } Ok(())
        }).unwrap();
    }
    assert!(first.ready() && second.ready() && original.is_none() && other.is_none());
    let mut permit = None;
    session.caller.turn_with_decoder(Default::default(), &mut session.decoder, |cx| { assert!(!first.begin_exclusive(&mut permit, cx)?); Ok(()) }).unwrap();
    assert!(permit.is_none());
    for _ in 0..1024 {
        if session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| first.begin_exclusive(&mut permit, cx)).unwrap() { break; }
    }
    assert!(permit.is_some());
    session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| {
        assert!(first.source(cx)?.is_none());
        assert_eq!(first.exclusive_mut(permit.as_ref().unwrap(), cx)?.unwrap()[0].1.as_ptr(), pointer);
        Ok(())
    }).unwrap();
    assert!(session.caller.turn_with_decoder(original_grant(), &mut session.decoder, |cx| second.exclusive_mut(permit.as_ref().unwrap(), cx).map(|_| ())).is_err());
    session.caller.cancel().cancel_now();
    session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| { assert!(first.exclusive_mut(permit.as_ref().unwrap(), cx)?.is_none()); Ok(()) }).unwrap();
    let mut retire = ControlledRetirement::retain(permit.take().unwrap());
    for _ in 0..4096 {
        if retire.terminal_is_empty() { break; }
        session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| retirement_step(&mut retire, cx)).unwrap();
    }
    assert!(retire.terminal_is_empty());
    for _ in 0..4096 {
        if first.empty() && second.empty() { break; }
        session.caller.retirement_turn_with_decoder(original_grant(), &mut session.decoder, |cx| {
            if !first.empty() { first.close(cx)?; } else if !second.empty() { second.close(cx)?; } Ok(())
        }).unwrap();
    }
    assert!(first.empty() && second.empty()); session.finish();
}
