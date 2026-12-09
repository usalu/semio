//! 🧪️ A paid active field projects wide records and closes every partial original without payload clones.
use semio_framework_test_fixtures::fixture_text;
use super::*;
macro_rules! wide_record{($($field:ident),*)=>{
 #[derive(crate::RetireOwned,crate::SnapshotProjection)]
#[value(crate="crate",boxed_original)]
 struct WideRecord{$($field:SealedShared<String>,)*}
 impl WideRecord{
  fn new(values:&serde_json::Value)->Self{let mut values=values.as_array().unwrap().iter();Self{$($field:{crate::projection_test_shared(values.next().unwrap().as_str().unwrap().to_owned())},)*}}
  fn roots(&self)->[&SealedShared<String>;12]{[$(&self.$field,)*]}
 }
};}
wide_record!(f00,f01,f02,f03,f04,f05,f06,f07,f08,f09,f10,f11);
#[derive(crate::RetireOwned,crate::SnapshotProjection)]
#[value(crate="crate",boxed_original)]
struct NestedRecord{left:WideRecord,right:WideRecord}
use crate::effect::{self,funded,cursor as drive};
fn exact(d:RetirementDemand)->RetainedCloneGrant{assert!(d.copy_bytes<=4096&&d.capacity_bytes<=4096,"original record frontier exceeds actual 4096 copy/capacity allowance: {d:?}");funded(d)}
fn check(p:crate::retained_clone::RetainedCloneProgress,g:RetainedCloneGrant,heap:(usize,usize)){assert!(p.fits(g));assert_eq!(heap,(p.retained_capacity_bytes,p.released_bytes));}
fn close<T:crate::retirement::RetireOwned>(value:T){let mut cursor=ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();for _ in 0..100000{if cursor.terminal_is_empty(){return;}let d=cursor.next_demand(4096).unwrap();assert!(d.copy_bytes<=4096&&d.capacity_bytes<=4096,"original record close scope={} demand={d:?}",std::any::type_name::<T>());let g=exact(d);let step=semio_framework_value_clone_source_testing::drive::drive(g,effect::CPU,|e|cursor.step(4096,e)).result.unwrap();assert!(step.progress().fits(g));}panic!("wide original record owner did not close");}
/// ♻️ Closes one erased cursor tree under real original actions, tallying its physical births and releases.
fn close_tree(cursor:&mut dyn crate::retirement::RetirementCursor,born:&mut usize,freed:&mut usize){
 use crate::retirement::RetirementStep;
 for _ in 0..1000{if cursor.terminal_is_empty(){return}let d=cursor.next_demand(4096).unwrap();let g=exact(d);let(step,heap)=effect::cursor_close(cursor,g);match step{
  RetirementStep::ChildProgress(mut child,p,_)=>{check(p,g,heap);*born+=heap.0;*freed+=heap.1;close_tree(&mut *child,born,freed);assert!(child.terminal_is_empty());*freed+=child.terminal_release_bytes().unwrap();drop(child)},
  RetirementStep::Progress(p,_)=>{check(p,g,heap);*born+=heap.0;*freed+=heap.1},
  _=>panic!("original record close turn must progress")}}
 panic!("original record cursor tree did not close");
}
/// 🏛️ Admits one value as the original shared allocation storage under its actual funded effect.
fn admitted<T:crate::retirement::RetireOwned+Send+Sync+'static>(value:T)->(crate::retirement::arc_custody::original::SharedOriginalStorage<T>,(usize,usize)){use crate::retirement::arc_custody::original::SharedOriginalStorage;let mut input=Some(value);let mut storage=None;let g=funded(SharedOriginalStorage::<T>::source_admission_demand().unwrap());let(turn,heap)=effect::observed(g,|e|SharedOriginalStorage::admit_from(&mut input,&mut storage,e));check(turn.result.unwrap().progress(),g,heap);(storage.expect("original storage birth"),heap)}
fn run<S:SnapshotProjection>(original:S,cut:usize,verify:impl Fn(&S,&S)){
 let law:serde_json::Value=serde_json::from_str(include_str!("boxed.json")).unwrap();let demand=crate::retirement::RetireOwned::boxed_original_demands(&original).unwrap();assert_eq!(demand.is_some(),law["boxedFieldIssuer"].as_bool().unwrap());let demand=demand.unwrap();assert!(demand.copy_bytes<=law["maximumBytes"].as_u64().unwrap()as usize);assert!(demand.capacity_bytes<=law["maximumBytes"].as_u64().unwrap()as usize);
 let mut source=crate::projection_test_source(original);
 let mut cursor=S::projection_seed();assert!(std::mem::size_of::<Option<S::Projection>>()<=S::projection_birth_demand().copy_bytes);
 for _ in 0..cut{if cursor.ready(){break;}let d=cursor.demands(source.borrow(),4096,1_000_000).unwrap();let g=exact(d);for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>denied.maximum_release_bytes-=1,4 if d.depth>0=>denied.maximum_depth-=1,_=>continue};let(step,heap)={let(o,h)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,denied);(o.result.unwrap(),h)};assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));assert_eq!(cursor.demands(source.borrow(),4096,1_000_000).unwrap(),d);}let(step,heap)={let(o,h)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,g);(o.result.unwrap(),h)};check(step.progress(),g,heap);assert_ne!(step.progress(),Default::default());}
 if cursor.ready(){let g=exact(cursor.take_demand().unwrap());let(o,heap)=drive::take(&mut cursor,g);let(output,p)=o.result.unwrap().unwrap();check(p,g,heap);verify(source.borrow().get(),<S::Output as super::super::ProjectionOutput<S>>::projected_value(&output));close(output);}else{assert!(cut<10000,"fully funded original record must complete");}
 drive::begin_close_quoted(&mut cursor).0.result.unwrap();for _ in 0..100000{if cursor.terminal_is_empty(){break;}let d=cursor.close_demands(4096).unwrap();let g=exact(d);for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>denied.maximum_release_bytes-=1,4 if d.depth>0=>denied.maximum_depth-=1,_=>continue};let(step,heap)={let(o,h)=drive::close_step(&mut cursor,4096,denied);(o.result.unwrap(),h)};assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));assert_eq!(cursor.close_demands(4096).unwrap(),d);}let(step,heap)={let(o,h)=drive::close_step(&mut cursor,4096,g);(o.result.unwrap(),h)};check(step.progress(),g,heap);assert!(step.progress()!=Default::default()||cursor.terminal_is_empty());}assert!(cursor.terminal_is_empty());assert_eq!(observe_retirement_allocations(||drop(cursor)).1,(0,0));effect::close_source(&mut source);
}
fn verify(original:&WideRecord,output:&WideRecord,expected:&serde_json::Value){let values:Vec<_>=output.roots().iter().map(|root|root.get().as_str()).collect();assert_eq!(serde_json::to_value(values).unwrap(),*expected);for(before,after)in original.roots().into_iter().zip(output.roots()){assert_eq!(before.identity(),after.identity());assert_eq!(before.get().as_ptr(),after.get().as_ptr());}}
#[test]
fn original_record_projection_stages_one_paid_field_and_preserves_all_cancellation_prefixes(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../🧳️record/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();for law in corpus["cases"].as_array().unwrap(){for cut in corpus["cancelCuts"].as_array().unwrap(){let cut=cut.as_u64().unwrap()as usize;run(WideRecord::new(&law["values"]),cut,|original,output|verify(original,output,&law["expected"]));run(NestedRecord{left:WideRecord::new(&law["values"]),right:WideRecord::new(&law["values"])},cut,|original,output|{verify(&original.left,&output.left,&law["expected"]);verify(&original.right,&output.right,&law["expected"]);});}}
}

#[test]
fn shared_original_field_constructor_never_requeries_a_transferred_field(){
 static SEEDS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
 struct CountedField(u8);
 impl crate::retirement::RetireOwned for CountedField{type RetirementCursor=<u8 as crate::retirement::RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{SEEDS.fetch_add(1,std::sync::atomic::Ordering::SeqCst);self.0.retirement_seed()}fn controlled_retirement_supported()->bool{true}}
 #[derive(crate::RetireOwned)]#[value(crate="crate")]struct Record{first:CountedField,second:u8}
 use crate::retirement::{RetireOwned,arc_custody::original::SharedOriginalRelease};
 let(storage,heap)=admitted(Record{first:CountedField(7),second:42});let(mut born,mut freed)=heap;let SharedOriginalRelease::Original(original)=storage.retire()else{panic!("single original")};let mut slot=Some(original);let g=exact(slot.as_ref().unwrap().get().shared_original_demands().unwrap().unwrap());let(turn,heap)=effect::observed(g,|e|Record::shared_original_retirement(&mut slot,e));let(mut cursor,p)=turn.result.unwrap().unwrap();check(p,g,heap);born+=heap.0;assert!(slot.is_none());
 assert_eq!(SEEDS.load(std::sync::atomic::Ordering::SeqCst),0);close_tree(&mut *cursor,&mut born,&mut freed);assert_eq!(SEEDS.load(std::sync::atomic::Ordering::SeqCst),1);assert!(cursor.terminal_is_empty());freed+=cursor.terminal_release_bytes().unwrap();drop(cursor);assert_eq!(born,freed);
}

#[test]
fn shared_original_refuses_an_unsupported_known_field_quote_before_extracting_the_field(){
 use crate::retirement::{RetireOwned,RetirementStep,arc_custody::original::{SharedOriginalStorage,SharedOriginalRelease}};
 static SUPPORTED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
 struct Field(u64);
 impl RetireOwned for Field{type RetirementCursor=<u64 as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{assert!(Self::controlled_retirement_supported());self.0.retirement_seed()}fn controlled_retirement_supported()->bool{SUPPORTED.load(std::sync::atomic::Ordering::SeqCst)}}
 #[derive(crate::RetireOwned)]#[value(crate="crate")]struct Record{field:Field}
 let(storage,heap)=admitted(Record{field:Field(42)});let(mut born,mut freed)=heap;let pointer=storage.identity();let SharedOriginalRelease::Original(original)=storage.retire()else{panic!("single original")};let mut slot=Some(original);let g=exact(slot.as_ref().unwrap().get().shared_original_demands().unwrap().unwrap());assert_eq!(slot.as_ref().unwrap().identity(),pointer);assert_eq!(slot.as_ref().unwrap().get().field.0,42);let(result,heap)={let(t,h)=effect::observed(g,|e|Record::shared_original_retirement(&mut slot,e));(t.result.unwrap().unwrap(),h)};let(mut cursor,p)=result;check(p,g,heap);born+=heap.0;SUPPORTED.store(false,std::sync::atomic::Ordering::SeqCst);let(result,heap)=observe_retirement_allocations(||cursor.next_demand(4096));assert_eq!(result.unwrap_err().kind,crate::ValueRefusalKind::UnsupportedOwner);assert_eq!(heap,(0,0));SUPPORTED.store(true,std::sync::atomic::Ordering::SeqCst);close_tree(&mut *cursor,&mut born,&mut freed);assert!(cursor.terminal_is_empty());freed+=cursor.terminal_release_bytes().unwrap();drop(cursor);assert_eq!(born,freed);
}

macro_rules! scalar_record{($name:ident;$($field:ident),*)=>{
 #[derive(crate::RetireOwned,crate::SnapshotProjection)]
 #[value(crate="crate",boxed_original)]
 struct $name{$($field:u64,)*}
};}
scalar_record!(SixtyFourFields;a00,a01,a02,a03,a04,a05,a06,a07,a08,a09,a10,a11,a12,a13,a14,a15,a16,a17,a18,a19,a20,a21,a22,a23,a24,a25,a26,a27,a28,a29,a30,a31,a32,a33,a34,a35,a36,a37,a38,a39,a40,a41,a42,a43,a44,a45,a46,a47,a48,a49,a50,a51,a52,a53,a54,a55,a56,a57,a58,a59,a60,a61,a62,a63);
/// 📏️ Every projection and close turn of a record with 64 fields stays within the declared per-turn bound, because turns are priced by the one active field and the record extent, never by the field count.
#[test]
fn sixty_four_field_record_projects_with_every_turn_within_the_declared_bound(){
 let bound=serde_json::from_str::<serde_json::Value>(include_str!("boxed.json")).unwrap()["maximumBytes"].as_u64().unwrap()as usize;assert_eq!(bound,4096);assert!(std::mem::size_of::<SixtyFourFields>()<=bound);
 let record=SixtyFourFields{a00:0,a01:1,a02:2,a03:3,a04:4,a05:5,a06:6,a07:7,a08:8,a09:9,a10:10,a11:11,a12:12,a13:13,a14:14,a15:15,a16:16,a17:17,a18:18,a19:19,a20:20,a21:21,a22:22,a23:23,a24:24,a25:25,a26:26,a27:27,a28:28,a29:29,a30:30,a31:31,a32:32,a33:33,a34:34,a35:35,a36:36,a37:37,a38:38,a39:39,a40:40,a41:41,a42:42,a43:43,a44:44,a45:45,a46:46,a47:47,a48:48,a49:49,a50:50,a51:51,a52:52,a53:53,a54:54,a55:55,a56:56,a57:57,a58:58,a59:59,a60:60,a61:61,a62:62,a63:63};
 let mut source=crate::projection_test_source(record);let mut cursor=SixtyFourFields::projection_seed();let mut turns=0;
 while !cursor.ready(){let d=cursor.demands(source.borrow(),4096,1_000_000).unwrap();assert!(d.copy_bytes<=bound&&d.capacity_bytes<=bound&&d.release_bytes<=bound,"projection turn exceeds the declared bound: {d:?}");let g=funded(d);let(o,heap)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,g);let step=o.result.unwrap();check(step.progress(),g,heap);turns+=1;assert!(turns<10_000);}
 let d=cursor.take_demand().unwrap();assert!(d.copy_bytes<=bound&&d.capacity_bytes<=bound);let g=funded(d);let(o,heap)=drive::take(&mut cursor,g);let(output,p)=o.result.unwrap().unwrap();check(p,g,heap);let projected=<<SixtyFourFields as SnapshotProjection>::Output as super::super::ProjectionOutput<SixtyFourFields>>::projected_value(&output);assert_eq!((projected.a00,projected.a31,projected.a63),(0,31,63));close(output);
 drive::begin_close_quoted(&mut cursor).0.result.unwrap();for _ in 0..100_000{if cursor.terminal_is_empty(){break}let d=cursor.close_demands(4096).unwrap();assert!(d.copy_bytes<=bound&&d.capacity_bytes<=bound&&d.release_bytes<=bound,"close turn exceeds the declared bound: {d:?}");let g=funded(d);let(o,heap)=drive::close_step(&mut cursor,4096,g);check(o.result.unwrap().progress(),g,heap);}
 assert!(cursor.terminal_is_empty());drop(cursor);effect::close_source(&mut source);
}

#[derive(crate::RetireOwned,crate::SnapshotProjection)]
#[value(crate="crate",boxed_original)]
struct BeyondTheBound{a:SixtyFourFields,b:SixtyFourFields,c:SixtyFourFields,d:SixtyFourFields,e:SixtyFourFields,f:SixtyFourFields,g:SixtyFourFields,h:SixtyFourFields,i:SixtyFourFields}
fn sixty_four()->SixtyFourFields{SixtyFourFields{a00:0,a01:1,a02:2,a03:3,a04:4,a05:5,a06:6,a07:7,a08:8,a09:9,a10:10,a11:11,a12:12,a13:13,a14:14,a15:15,a16:16,a17:17,a18:18,a19:19,a20:20,a21:21,a22:22,a23:23,a24:24,a25:25,a26:26,a27:27,a28:28,a29:29,a30:30,a31:31,a32:32,a33:33,a34:34,a35:35,a36:36,a37:37,a38:38,a39:39,a40:40,a41:41,a42:42,a43:43,a44:44,a45:45,a46:46,a47:47,a48:48,a49:49,a50:50,a51:51,a52:52,a53:53,a54:54,a55:55,a56:56,a57:57,a58:58,a59:59,a60:60,a61:61,a62:62,a63:63}}
/// 🧱️ An inline record extent beyond the bound is never silently reduced or paged: its candidate quote shows the whole extent and an under-funded turn changes nothing.
#[test]
fn record_extent_beyond_the_bound_stays_visible_and_unfunded_turns_change_nothing(){
 let extent=std::mem::size_of::<BeyondTheBound>();assert!(extent>4096);
 let mut source=crate::projection_test_source(BeyondTheBound{a:sixty_four(),b:sixty_four(),c:sixty_four(),d:sixty_four(),e:sixty_four(),f:sixty_four(),g:sixty_four(),h:sixty_four(),i:sixty_four()});let mut cursor=BeyondTheBound::projection_seed();
 for _ in 0..1000{let d=cursor.demands(source.borrow(),4096,1_000_000).unwrap();if d.capacity_bytes>0{assert_eq!(d.capacity_bytes,extent);let g=funded(d);let short=RetainedCloneGrant{maximum_capacity_bytes:4096,..g};let(o,heap)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,short);assert_eq!(o.result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));assert_eq!(cursor.demands(source.borrow(),4096,1_000_000).unwrap(),d);break}let g=funded(d);let(o,heap)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,g);check(o.result.unwrap().progress(),g,heap);}
 drive::begin_close_quoted(&mut cursor).0.result.unwrap();for _ in 0..100_000{if cursor.terminal_is_empty(){break}let g=funded(cursor.close_demands(4096).unwrap());let(o,heap)=drive::close_step(&mut cursor,4096,g);check(o.result.unwrap().progress(),g,heap);}
 assert!(cursor.terminal_is_empty());drop(cursor);effect::close_source(&mut source);
}
