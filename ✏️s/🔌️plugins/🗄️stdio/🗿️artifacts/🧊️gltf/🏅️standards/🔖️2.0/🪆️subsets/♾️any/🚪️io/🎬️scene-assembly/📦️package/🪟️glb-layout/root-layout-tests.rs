//! 🧪️ Selected original package GLB ranges match the borrowed reader.
use super::*;
use super::super::{HeaderError,PackageGlbLayout};
use super::super::super::intake::{PackageCollection,PackageMemberBytes,PackageSnapshotInput};
use super::super::super::root_policy::selector::PackageRootSelection;
use semio_framework_value::{effect_fixture,RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::ops::Range;

fn wide()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}
fn exact(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn snapshot_for(input:&[u8])->(PackageSnapshotInput,usize){
 let mut collection=PackageCollection::default();let g=wide();
 for (name,bytes) in [(b"nested/other.gltf".as_slice(),b"{}" as &[u8]),(b"root.glb".as_slice(),input)]{
  effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.begin_path(name,e)).unwrap().unwrap();
  while !collection.path_done(){effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.advance_path(name,e)).unwrap();}
  effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.finish_path(e)).unwrap().unwrap();
  effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.begin_member(bytes.len(),e)).unwrap().unwrap();
  let mut member=PackageMemberBytes::new(bytes.len()).unwrap();let mut offset=0;
  while offset<bytes.len(){
   while member.bytes().reserved_byte_slots()==0{effect_fixture::with_effect(g,1<<20,&mut None,|e|member.reserve(e)).unwrap();}
   let turn=effect_fixture::with_effect(g,1<<20,&mut None,|e|member.append_span(&bytes[offset..],e)).unwrap();offset+=turn.result.unwrap().unwrap().0;
  }
  let mut body=None;effect_fixture::with_effect(g,1<<20,&mut None,|e|member.handoff(&mut body,e)).unwrap().unwrap();
  while collection.member_slot_demand().unwrap().is_some(){effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.reserve_member_slot(e)).unwrap();}
  effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.adopt_verified_member(&mut body,e)).unwrap().unwrap();
  effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.commit_member(e)).unwrap().unwrap();
 }
 let mut original=None;effect_fixture::with_effect(g,1<<20,&mut None,|e|collection.handoff(true,&mut original,e)).unwrap().unwrap();
 let mut selector=PackageRootSelection::default();effect_fixture::with_effect(g,1<<20,&mut None,|e|selector.receive(&mut original,e)).unwrap().unwrap();
 for _ in 0..100_000{if selector.ready(){break}effect_fixture::with_effect(g,1<<20,&mut None,|e|selector.step(e)).unwrap();}
 assert!(selector.ready());let mut returned=None;let (_,winner)=effect_fixture::with_effect(g,1<<20,&mut None,|e|selector.take(&mut returned,e)).unwrap().unwrap();
 (returned.unwrap(),winner.unwrap())
}
fn borrowed(source:&PackageSnapshotInput,ordinal:usize,maximum:usize)->Result<(Range<usize>,Option<Range<usize>>,usize),GlbChunkError>{
 let g=wide();let mut reader=effect_fixture::with_effect(g,1<<20,&mut None,|e|PackageGlbLayout::start(source,ordinal,maximum,e)).unwrap().unwrap();
 let error=loop{match effect_fixture::with_effect(g,1<<20,&mut None,|e|reader.advance(e)){Ok(Some(_))=>{},Ok(None)=>break None,Err(HeaderError::Layout(error))=>break Some(error),Err(HeaderError::Source(error))=>panic!("{error:?}")}};
 if let Some(error)=error{while !reader.is_closed(){effect_fixture::with_effect(g,1<<20,&mut None,|e|reader.close(e)).unwrap().unwrap();}return Err(error)}
 let mut selected=None;effect_fixture::with_effect(g,1<<20,&mut None,|e|reader.take_layout(&mut selected,e)).unwrap().unwrap();
 let result=selected.unwrap();Ok((result.ranges().json.clone(),result.ranges().bin.clone(),result.ranges().opaque_count))
}
fn direct(input:&[u8])->Result<crate::standards::v2_0::subsets::any::io::import::GlbChunkRanges,GlbChunkError>{
 let mut reader=crate::standards::v2_0::subsets::any::io::import::GlbChunkCursor::start(input)?;
 while !reader.advance(input)?{}
 reader.finish()
}
fn close(reader:&mut PackageGlbRootLayout){
 while let Some((d,w))=reader.close_demand(){
  assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|reader.close(e)).unwrap().is_none());
  effect_fixture::with_effect(exact(d),w,&mut None,|e|reader.close(e)).unwrap().unwrap();
 }
}
#[test]
fn selected_package_glb_checks_all_chunks_without_retaining_a_source_borrow(){
 let law:serde_json::Value=serde_json::from_str(include_str!("root-layout-fixture.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){
  let bytes:Vec<u8>=case["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
  let(mut snapshot,ordinal)=snapshot_for(&bytes);assert_eq!(ordinal,law["chosenOrdinal"].as_u64().unwrap() as usize);
  for limit in law["spanLimits"].as_array().unwrap(){
   let maximum=limit.as_u64().unwrap() as usize;let expected=borrowed(&snapshot,ordinal,maximum);
   if case["name"]=="json-bin"&&maximum==3{
    let(mut cancel,_)=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|PackageGlbRootLayout::start(ordinal,maximum,e)).unwrap().unwrap();
    for _ in 0..4{let(d,w)=cancel.next_demand(&snapshot).unwrap().unwrap();effect_fixture::with_effect(exact(d),w,&mut None,|e|cancel.advance(&snapshot,e)).unwrap().unwrap();}
    assert!(!cancel.ready());close(&mut cancel);assert!(cancel.is_closed());
   }
   let(d,w)=PackageGlbRootLayout::birth_demand();assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|PackageGlbRootLayout::start(ordinal,maximum,e)).unwrap().is_none());
   let(mut reader,_)=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageGlbRootLayout::start(ordinal,maximum,e)).unwrap().unwrap();
   let mut source=Some(snapshot);let mut failure=None;
   for _ in 0..100_000{
    if reader.ready(){break}
    let current=source.take().unwrap();let(d,w)=reader.next_demand(&current).unwrap().unwrap();
    assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|reader.advance(&current,e)).unwrap().is_none());
    match effect_fixture::with_effect(exact(d),w,&mut None,|e|reader.advance(&current,e)){
     Ok(Some(progress))=>assert!(progress.fits(exact(d))),
     Err(RootLayoutError::Layout(error,progress))=>{assert!(progress.fits(exact(d)));failure=Some(error)},
     Err(RootLayoutError::Source(error))=>panic!("{error:?}"),
     Ok(None)=>panic!("funded scan made no progress"),
    }
    source=Some(current);if failure.is_some(){break}
   }
   if let Some(error)=failure{
    assert_eq!(expected.err(),Some(error));assert_eq!(direct(&bytes).err(),Some(error));assert!(format!("{error:?}").starts_with(case["error"].as_str().unwrap()));close(&mut reader);
   }else{
    assert!(reader.ready());let(d,w)=PackageGlbRootLayout::take_demand();let mut output=None;
    assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|reader.take(&mut output,e)).unwrap().is_none());
    effect_fixture::with_effect(exact(d),w,&mut None,|e|reader.take(&mut output,e)).unwrap().unwrap();
    let selected=output.unwrap();assert_eq!(selected.ordinal,ordinal);let expected=expected.unwrap();
    assert_eq!(selected.ranges.json,expected.0);assert_eq!(selected.ranges.bin,expected.1);assert_eq!(selected.ranges.opaque_count,expected.2);
    assert_eq!(selected.ranges.opaque_count,case["opaqueCount"].as_u64().unwrap() as usize);
    assert_eq!(direct(&bytes).unwrap().opaque_count,selected.ranges.opaque_count);
    let extent=case["json"].as_array().unwrap();assert_eq!(selected.ranges.json,extent[0].as_u64().unwrap() as usize..extent[1].as_u64().unwrap() as usize);
    let decoded:serde_json::Value=serde_json::from_slice(&bytes[selected.ranges.json.clone()]).unwrap();assert_eq!(decoded["asset"]["version"],"2.0");
    let bin=case["bin"].as_array().map(|value|value[0].as_u64().unwrap() as usize..value[1].as_u64().unwrap() as usize);assert_eq!(selected.ranges.bin,bin);
   }
   assert!(reader.is_closed());snapshot=source.unwrap();
  }
  let mut retirement=ControlledRetirement::new(snapshot).map_err(|(error,_)|error).unwrap();
  for _ in 0..100_000{if retirement.terminal_is_empty(){break}let turn=effect_fixture::with_effect(wide(),1<<20,&mut None,|e|retirement.step(4096,e));effect_fixture::settled(turn).result.unwrap();}
  assert!(retirement.terminal_is_empty());
 }
}
