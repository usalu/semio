//! 🧪️ Neutral multi-effect backbone turn custody laws.
use super::*;
use semio_framework::kernel::{Effect,MessageEndpoint,BackboneEffectOrigin};
use semio_framework_value::{retained_clone::{RetainedCloneClose,RetainedCloneGrant},RetainedWorkPoll};
#[path = "../../../../../../../../🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;
fn grant()->RetainedCloneGrant {RetainedCloneGrant {maximum_items:2,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8}}
fn retire<T:semio_framework_value::RetireOwned>(owner:T) {
 let mut owner=Some(owner);let mut close=RetainedCloneClose::vacant();
 for _ in 0..256 {if owner.is_none()&&close.is_empty(){break}original_effect::with_effect(grant(),4096,&mut None,|e|{if close.is_empty(){close.begin_granted(&mut owner,e).result.unwrap();}else if let RetainedWorkPoll::Complete(turn)=close.step_granted(256,e){turn.result.unwrap();}});}
 assert!(owner.is_none()&&close.is_empty());
}
fn effects()->Vec<Effect> {let v:Vec<_>=include_str!("🔣️turns.txt").trim().split('|').collect();let bytes=|x:&str|x.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();vec![
 Effect::RequestSync,
 Effect::SendMessage {target:MessageEndpoint::Backbone{uri:v[0].into()},payload:bytes(v[1]),origin:None},
 Effect::SendMessage {target:MessageEndpoint::Backbone{uri:"doc:other".into()},payload:vec![9],origin:None},
 Effect::SendMessage {target:MessageEndpoint::Backbone{uri:v[0].into()},payload:bytes(v[4]),origin:Some(BackboneEffectOrigin {operation:v[2].parse().unwrap(),admission_generation:v[3].parse().unwrap()})},
]}
#[test]
fn paid_turn_capture_keeps_order_and_scopes_until_complete() {
 let source=effects();let actor="doc:test";let mut capture=original_effect::with_effect(grant(),4096,&mut None,|e|McpBackboneTurnCapture::new(actor,&source,2,4,e)).unwrap().unwrap().0;
 assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|e|capture.take(e)),Err(McpBackboneTurnError::Incomplete)));
 let short=capture.next_work_units().unwrap()-1;let before=capture.progress();
 assert_eq!(original_effect::with_effect(grant(),short,&mut None,|e|capture.advance(actor,&source,e)).unwrap(),RetainedCloneProgress::default());assert_eq!(capture.progress(),before);
 let zero=RetainedCloneGrant {maximum_items:0,..grant()};let before=capture.progress();
 assert_eq!(original_effect::with_effect(zero,4096,&mut None,|e|capture.advance(actor,&source,e)).unwrap(),RetainedCloneProgress::default());assert_eq!(capture.progress(),before);
 for _ in 0..1000 {if capture.is_ready(){break}original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance(actor,&source,e)).unwrap();}
 assert!(capture.is_ready());let (rows,_)=original_effect::with_effect(grant(),1,&mut None,|e|capture.take(e)).unwrap().unwrap();
 assert_eq!(rows.len(),2);assert_eq!(rows[0].bytes,[1,2,3]);assert_eq!(rows[0].origin,None);assert_eq!(rows[1].bytes,[255]);assert_eq!(rows[1].origin.unwrap().operation,u64::MAX);assert_eq!(rows[1].origin.unwrap().admission_generation,9007199254740993);retire(rows);
}
#[test]
fn turn_capture_rejects_replaced_source_and_retires_partial_output() {
 let source=effects();let replacement=effects();let actor="doc:test";let mut capture=original_effect::with_effect(grant(),4096,&mut None,|e|McpBackboneTurnCapture::new(actor,&source,2,4,e)).unwrap().unwrap().0;
 for _ in 0..8 {original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance(actor,&source,e)).unwrap();}
 assert!(matches!(original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance(actor,&replacement,e)),Err(McpBackboneTurnError::Source)));
 capture.cancel();for _ in 0..1000 {if capture.is_empty(){break}original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance(actor,&source,e)).unwrap();}assert!(capture.is_empty());
}

#[test]
fn turn_limit_refuses_before_copying_or_publishing() {
 let source=effects();let actor="doc:test";let mut capture=original_effect::with_effect(grant(),4096,&mut None,|e|McpBackboneTurnCapture::new(actor,&source,1,4,e)).unwrap().unwrap().0;
 let mut refused=false;for _ in 0..32 {match original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance(actor,&source,e)){Ok(_)=>{},Err(McpBackboneTurnError::Capacity)=>{refused=true;assert_eq!(capture.last_turn_progress().copied_items,1);break},Err(_)=>panic!("unexpected refusal")}}
 assert!(refused);assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|e|capture.take(e)),Err(McpBackboneTurnError::Incomplete)));capture.cancel();
 for _ in 0..1000 {if capture.is_empty(){break}original_effect::with_effect(grant(),4096,&mut None,|e|capture.advance(actor,&source,e)).unwrap();}assert!(capture.is_empty());
}
