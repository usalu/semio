//! 🧪️ Original package pages copy into one paid, privately owned vector.
use super::*;
use super::super::super::intake::{PackageCollection,PackageMemberBytes,PackageSnapshotInput};
use semio_framework_value::{effect_fixture,RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn wide()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}
fn exact(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn snapshot_for(input:&[u8])->PackageSnapshotInput{
 let mut collection=PackageCollection::default();let name=b"member.bin";let g=wide();
 effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.begin_path(name,e)).unwrap().unwrap();
 while !collection.path_done(){effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.advance_path(name,e)).unwrap();}
 effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.finish_path(e)).unwrap().unwrap();
 effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.begin_member(input.len(),e)).unwrap().unwrap();
 let mut member=PackageMemberBytes::new(input.len()).unwrap();let mut offset=0;
 while offset<input.len(){
  while member.bytes().reserved_byte_slots()==0{effect_fixture::with_effect(g,1<<20,&mut None,|e|member.reserve(e)).unwrap();}
  let turn=effect_fixture::with_effect(g,1<<20,&mut None,|e|member.append_span(&input[offset..],e)).unwrap();offset+=turn.result.unwrap().unwrap().0;
 }
 let mut body=None;effect_fixture::with_effect(g,1<<20,&mut None,|e|member.handoff(&mut body,e)).unwrap().unwrap();
 while collection.member_slot_demand().unwrap().is_some(){effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.reserve_member_slot(e)).unwrap();}
 effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.adopt_verified_member(&mut body,e)).unwrap().unwrap();
 effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.commit_member(e)).unwrap().unwrap();
 let mut result=None;effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.handoff(true,&mut result,e)).unwrap().unwrap();result.unwrap()
}
fn birth(start:usize,end:usize,maximum:usize)->PackageMemberRangeCopy{
 let(d,w)=PackageMemberRangeCopy::birth_demand();let mut actual=None;
 assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut actual,|e|PackageMemberRangeCopy::new(0,start..end,maximum,e)).unwrap().is_none());
 effect_fixture::with_effect(exact(d),w,&mut actual,|e|PackageMemberRangeCopy::new(0,start..end,maximum,e)).unwrap().unwrap().0
}
fn finish_cancel(copy:&mut PackageMemberRangeCopy){
 assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),1,&mut None,|e|copy.begin_close(e)).unwrap().is_none());
 effect_fixture::with_effect(wide(),1,&mut None,|e|copy.begin_close(e)).unwrap().unwrap();
 while let Some((d,w))=copy.close_demand().unwrap(){
  assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|copy.close(e)).unwrap().is_none());
  let progress=effect_fixture::with_effect(exact(d),w,&mut None,|e|copy.close(e)).unwrap().unwrap();assert!(progress.fits(exact(d)));
 }
 assert!(copy.terminal_is_empty());
}

#[test]
fn copies_neutral_ranges_with_denial_handoff_and_cancel(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/cases.json")).unwrap();
 let input=law["seed"].as_str().unwrap().repeat(law["repeat"].as_u64().unwrap() as usize);
 let source=snapshot_for(input.as_bytes());
 for case in law["cases"].as_array().unwrap().iter().filter(|case|case.get("expected").is_some()){
  let start=case["start"].as_u64().unwrap() as usize;let end=case["end"].as_u64().unwrap() as usize;let maximum=case["maxSpan"].as_u64().unwrap() as usize;
  let mut copy=birth(start,end,maximum);
  while !copy.ready(){
   let(d,w)=copy.next_demand(&source,256).unwrap().unwrap();let before=copy.cursor.position();let offered=copy.cursor.offered();
   assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|copy.advance(&source,e)).unwrap().is_none());
   assert_eq!((copy.cursor.position(),copy.cursor.offered()),(before,offered));
   let mut actual=None;let progress=effect_fixture::with_effect(exact(d),w,&mut actual,|e|copy.advance(&source,e)).unwrap().unwrap();
   assert!(progress.fits(exact(d)));if let Some(capacity)=actual{assert_eq!(capacity,progress.retained_capacity_bytes);}
  }
  let(d,w)=copy.handoff_demand().unwrap();let mut output=None;
  assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|copy.handoff(&mut output,e)).unwrap().is_none());assert!(output.is_none());
  effect_fixture::with_effect(exact(d),w,&mut None,|e|copy.handoff(&mut output,e)).unwrap().unwrap();assert!(copy.terminal_is_empty());
  let mut wire=output.take().unwrap();assert_eq!(wire.bytes().unwrap(),case["expected"].as_str().unwrap().as_bytes());
  let(d,w)=wire.close_demand().unwrap();assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|wire.close(e)).unwrap().is_none());
  let progress=effect_fixture::with_effect(exact(d),w,&mut None,|e|wire.close(e)).unwrap().unwrap();assert_eq!(progress.released_bytes,d.release_bytes);assert!(wire.terminal_is_empty());
 }
 let mut partial=birth(0,input.len(),17);
 while partial.cursor.offered()==0{let(d,w)=partial.next_demand(&source,256).unwrap().unwrap();effect_fixture::with_effect(exact(d),w,&mut None,|e|partial.advance(&source,e)).unwrap().unwrap();}
 assert!(!partial.wire.as_ref().unwrap().bytes().unwrap().is_empty());finish_cancel(&mut partial);
 let mut invalid=birth(input.len()-1,input.len()+1,16);let(d,w)=invalid.next_demand(&source,256).unwrap().unwrap();
 assert!(effect_fixture::with_effect(exact(d),w,&mut None,|e|invalid.advance(&source,e)).is_err());finish_cancel(&mut invalid);
 let mut retirement=ControlledRetirement::new(source).map_err(|(error,_)|error).unwrap();
 for _ in 0..100_000{if retirement.terminal_is_empty(){break}let turn=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|retirement.step(4096,e));effect_fixture::settled(turn).result.unwrap();}
 assert!(retirement.terminal_is_empty());
}
