//! 🧪️ Original archive pages encode exactly once into one paid URI owner.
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
fn close_image(uri:&mut PackageImageUri){
 if !uri.is_closing(){assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),1,&mut None,|e|uri.begin_close(e)).unwrap().is_none());effect_fixture::with_effect(wide(),1,&mut None,|e|uri.begin_close(e)).unwrap().unwrap();}
 while let Some((d,w))=uri.close_demand().unwrap(){assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|uri.close(e)).unwrap().is_none());let p=effect_fixture::with_effect(exact(d),w,&mut None,|e|uri.close(e)).unwrap().unwrap();assert!(p.fits(exact(d)))}assert!(uri.terminal_is_empty());
}
fn close_source(source:PackageSnapshotInput){let mut r=ControlledRetirement::new(source).map_err(|(e,_)|e).unwrap();for _ in 0..100_000{if r.terminal_is_empty(){break}let turn=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|r.step(4096,e));effect_fixture::settled(turn).result.unwrap();}assert!(r.terminal_is_empty())}
#[test]
fn paged_original_images_match_neutral_uri_under_exact_denial(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("image-uri-cases.json")).unwrap();
 for row in cases.as_array().unwrap(){let bytes:Vec<u8>=row["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();let source=snapshot_for(&bytes);let mime=row["declared"].as_str();let expected=row["expected"].as_str().unwrap();let(d,w)=PackageImageUri::birth_demand();
  assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|PackageImageUri::new(&source,0,bytes.len(),mime,expected.len(),e)).unwrap().is_none());
  let mut uri=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageImageUri::new(&source,0,bytes.len(),mime,expected.len(),e)).unwrap().unwrap().0;
  for turn in 0..100_000{if uri.ready(){break}let(d,w)=uri.next_demand(&source,mime,512,1<<20).unwrap().unwrap();assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|uri.advance(&source,mime,e)).unwrap().is_none());let mut actual=None;let p=effect_fixture::with_effect(exact(d),w,&mut actual,|e|uri.advance(&source,mime,e)).unwrap().unwrap();assert!(p.fits(exact(d)));if let Some(c)=actual{assert_eq!(c,p.retained_capacity_bytes)}assert!(turn<99_999)}
  let ptr=uri.output.as_ref().unwrap().as_ptr();let(d,w)=uri.handoff_demand().unwrap();let mut result=None;assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|uri.handoff(&mut result,e)).unwrap().is_none());effect_fixture::with_effect(exact(d),w,&mut None,|e|uri.handoff(&mut result,e)).unwrap().unwrap();assert!(uri.terminal_is_empty());let result=result.unwrap();assert_eq!(result,expected);assert_eq!(result.as_ptr(),ptr);
  let mut owner=ControlledRetirement::new(result).map_err(|(e,_)|e).unwrap();for _ in 0..100_000{if owner.terminal_is_empty(){break}let turn=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|owner.step(4096,e));effect_fixture::settled(turn).result.unwrap();}assert!(owner.terminal_is_empty());close_source(source);
 }
}
#[test]
fn cancelled_page_offer_and_refused_length_retire_without_handoff(){
 let bytes=vec![42u8;5000];let source=snapshot_for(&bytes);let(d,w)=PackageImageUri::birth_demand();let mut uri=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageImageUri::new(&source,0,bytes.len(),None,1<<20,e)).unwrap().unwrap().0;
 while uri.pending==0{let(d,w)=uri.next_demand(&source,None,512,1<<20).unwrap().unwrap();effect_fixture::with_effect(exact(d),w,&mut None,|e|uri.advance(&source,None,e)).unwrap().unwrap();}close_image(&mut uri);
 let mut refused=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageImageUri::new(&source,0,bytes.len(),None,1,e)).unwrap().unwrap().0;
 let mut saw_error=false;for _ in 0..100_000{let(d,w)=refused.next_demand(&source,None,512,1<<20).unwrap().unwrap();if effect_fixture::with_effect(exact(d),w,&mut None,|e|refused.advance(&source,None,e)).is_err(){saw_error=true;break}}assert!(saw_error&&refused.output.is_none());close_image(&mut refused);close_source(source);
}

#[test]
fn foreign_source_and_partial_output_are_closed(){
 let bytes=vec![7u8;5000];let source=snapshot_for(&bytes);let foreign=snapshot_for(&bytes);let mime=String::from("image/custom");let other=String::from("image/custom");let(d,w)=PackageImageUri::birth_demand();
 let mut uri=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageImageUri::new(&source,0,bytes.len(),Some(&mime),1<<20,e)).unwrap().unwrap().0;
 assert!(uri.next_demand(&foreign,Some(&mime),512,1<<20).is_err());assert!(uri.next_demand(&source,Some(&other),512,1<<20).is_err());
 for turn in 0..100_000{if uri.output.as_ref().is_some_and(|s|s.len()>32){break}let(d,w)=uri.next_demand(&source,Some(&mime),512,1<<20).unwrap().unwrap();effect_fixture::with_effect(exact(d),w,&mut None,|e|uri.advance(&source,Some(&mime),e)).unwrap().unwrap();assert!(turn<99_999)}
 assert!(uri.output.as_ref().is_some_and(|s|s.len()>32));close_image(&mut uri);close_source(source);close_source(foreign);
}
