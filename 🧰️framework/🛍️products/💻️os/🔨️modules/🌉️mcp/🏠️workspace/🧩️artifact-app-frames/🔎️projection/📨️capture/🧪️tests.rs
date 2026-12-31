//! 🧪️ Neutral paid backbone capture vectors.
use super::*;
use semio_framework_value::{retained_clone::{RetainedCloneClose,RetainedCloneGrant},RetainedWorkPoll};
#[path = "../../../../../../../../🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 2, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 } }
fn retire<T: semio_framework_value::RetireOwned>(owner:T) {
    let mut owner=Some(owner); let mut close=RetainedCloneClose::vacant();
    for _ in 0..128 {
        if owner.is_none() && close.is_empty() { break }
        original_effect::with_effect(grant(),4096,&mut None,|effect| {
            if close.is_empty() { close.begin_granted(&mut owner,effect).result.unwrap(); }
            else if let RetainedWorkPoll::Complete(turn)=close.step_granted(256,effect) { turn.result.unwrap(); }
        });
    }
    assert!(owner.is_none() && close.is_empty());
}
#[test]
fn paid_capture_preserves_payload_origin_and_original_source() {
    for line in include_str!("🔣️.txt").lines() {
        let fields:Vec<_>=line.split('|').collect();
        let payload:Vec<u8>=fields[3].as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let origin=(fields[0]=="scoped").then(||BackboneEffectOrigin { operation:fields[1].parse().unwrap(), admission_generation:fields[2].parse().unwrap() });
        let effect=Effect::SendMessage { target:MessageEndpoint::Backbone { uri:"doc:test".into() }, payload, origin };
        let original=match &effect {Effect::SendMessage{payload,..}=>payload.as_ptr(),_=>unreachable!()};
        let denied=RetainedCloneGrant {maximum_items:0,..grant()};
        assert!(original_effect::with_effect(denied,4096,&mut None,|e|McpBackboneCapture::new("doc:test",&effect,4096,e)).unwrap().is_none());
        let mut capture=original_effect::with_effect(grant(),4096,&mut None,|e|McpBackboneCapture::new("doc:test",&effect,4096,e)).unwrap().unwrap().0;
        let zero=RetainedCloneGrant {maximum_items:0,..grant()};
        assert_eq!(original_effect::with_effect(zero,4096,&mut None,|e|capture.advance("doc:test",&effect,e)).unwrap(),RetainedCloneProgress::default());
        assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|e|capture.take(e)),Err(McpBackboneCaptureError::Incomplete)));
        for _ in 0..64 {if capture.is_ready(){break}original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance("doc:test",&effect,e)).unwrap();}
        assert!(capture.is_ready());
        let (output,_)=original_effect::with_effect(grant(),1,&mut None,|e|capture.take(e)).unwrap().unwrap();
        let Effect::SendMessage{payload,..}=&effect else {unreachable!()};
        assert_eq!(payload.as_ptr(),original); assert_eq!(output.bytes,*payload); assert_eq!(output.origin,origin);
        retire(output); retire(capture);
    }
}
#[test]
fn rejected_replacement_and_cancel_keep_private_owner() {
    let one=Effect::SendMessage {target:MessageEndpoint::Backbone{uri:"doc:test".into()},payload:vec![1,2,3],origin:None};
    let two=Effect::SendMessage {target:MessageEndpoint::Backbone{uri:"doc:test".into()},payload:vec![1,2,3],origin:None};
    let mut capture=original_effect::with_effect(grant(),4096,&mut None,|e|McpBackboneCapture::new("doc:test",&one,3,e)).unwrap().unwrap().0;
    original_effect::with_effect(grant(),1,&mut None,|e|capture.advance("doc:test",&one,e)).unwrap();
    assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|e|capture.advance("doc:test",&two,e)),Err(McpBackboneCaptureError::Source)));
    capture.cancel();
    assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|e|capture.take(e)),Err(McpBackboneCaptureError::Stopped)));
    retire(capture);
}

#[test]
fn empty_payload_does_not_alias_another_effect_owner() {
    let one=Effect::SendMessage {target:MessageEndpoint::Backbone{uri:"doc:test".into()},payload:Vec::new(),origin:None};
    let two=Effect::SendMessage {target:MessageEndpoint::Backbone{uri:"doc:test".into()},payload:Vec::new(),origin:None};
    let mut capture=original_effect::with_effect(grant(),4096,&mut None,|e|McpBackboneCapture::new("doc:test",&one,3,e)).unwrap().unwrap().0;
    assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|e|capture.advance("doc:test",&two,e)),Err(McpBackboneCaptureError::Source)));
    capture.cancel();retire(capture);
}
