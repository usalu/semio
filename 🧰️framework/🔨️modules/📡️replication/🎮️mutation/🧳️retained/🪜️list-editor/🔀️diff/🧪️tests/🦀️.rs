//! 🧪️ The funded list diff apply ends in the rows the cold algebra yields, refuses with the cold codes and messages, quotes every turn exactly and leaks nothing when cancelled before any turn, on `Vec` and `PagedList` rows.
#[path="../../../../../../🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use post_fixture::PostFixture;
use super::*;
use crate::retained::{RetainedDiffPreflightStep,begin_retained_diff,preflight_retained_diff_into,recover_preflight_retained_diff_into,retained_diff_birth_demand,RetainedDiffFragment,RetainedDiffOwner,Reply};
use crate::{MutationMessage};
use semio_framework_mutation_diff::{ApplyCapability,ListDeltaView,MutationApplyError};
use semio_framework_value::retained_clone::RetainedCloneRef;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::OriginalRetirementFailure;
use semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode;
use semio_framework_value_clone_source_testing::{drive::{drive,drive_reply},FixtureSource};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeDecodeProgress};
use semio_os_list_delta::{list_delta,KeyOf,RowPatch};

struct RowKey;
impl KeyOf<Row> for RowKey{type Key=u64;fn key_of(row:&Row)->u64{row.id}}
impl RowPatch<Row> for Patch{
 fn commit_into(&self,row:&mut Row,_:ApplyCapability)->Result<(),MutationApplyError>{if let Some(label)=&self.label{row.label=label.clone()}if let Some(pad)=&self.pad{row.pad=pad.clone()}Ok(())}
 fn absorb(&mut self,later:Self){if later.label.is_some(){self.label=later.label}if later.pad.is_some(){self.pad=later.pad}}
 fn inverse(&self,row:&Row)->Self{Patch{label:self.label.as_ref().map(|_|row.label.clone()),pad:self.pad.as_ref().map(|_|row.pad.clone())}}
 fn is_empty(&self)->bool{self.label.is_none()&&self.pad.is_none()}
}
impl RetainedKeyBytes for Row{fn key_len(&self)->usize{self.id.key_len()}fn key_byte(&self,at:usize)->u8{self.id.key_byte(at)}}
list_delta!{#[derive(semio_framework_value::RetireOwned)] VecDelta{removal:VecRemoval,insertion:VecInsertion,relocation:VecRelocation,modification:VecModification,row:Row,patch:Patch,list:Vec<Row>,key:u64 = by RowKey,native}}
list_delta!{#[derive(semio_framework_value::RetireOwned)] PagedDelta{removal:PagedRemoval,insertion:PagedInsertion,relocation:PagedRelocation,modification:PagedModification,row:Row,patch:Patch,list:Paged,key:u64 = by RowKey,native}}
crate::retained_list_diff_fragment!(VecDelta,Row,Vec<Row>);
crate::retained_list_diff_fragment!(PagedDelta,Row,Paged);

trait Delta<S:Build>:ListDeltaView<Row=Row,Patch=Patch,Key=u64>+RetainedDiffFragment<S>+Clone+std::fmt::Debug{
 fn make(base:&[u64],e:&Edits,modified:&[(u64,Patch)])->Self;
 fn cold(&self,base:&[u64])->Result<Vec<Row>,MutationApplyError>;
 fn raw(removed:&[(u64,usize)],moved:&[(u64,usize,usize)],inserted:&[(usize,u64)],modified:&[(u64,Patch)])->Self;
}
macro_rules! delta_impl{($delta:ident,$removal:ident,$insertion:ident,$relocation:ident,$modification:ident,$store:ty)=>{
 impl Delta<$store> for $delta{
  fn make(base:&[u64],e:&Edits,modified:&[(u64,Patch)])->Self{
   Self::raw(&e.removed.iter().map(|&at|(base[at],at)).collect::<Vec<_>>(),&e.moved.iter().map(|&(from,to)|(base[from],from,to)).collect::<Vec<_>>(),&e.inserted.iter().enumerate().map(|(k,&at)|(at,1000+k as u64)).collect::<Vec<_>>(),modified)
  }
  fn raw(removed:&[(u64,usize)],moved:&[(u64,usize,usize)],inserted:&[(usize,u64)],modified:&[(u64,Patch)])->Self{
   $delta{removed:removed.iter().map(|&(id,index)|$removal{id,index}).collect(),moved:moved.iter().map(|&(id,from,to)|$relocation{id,from,to}).collect(),inserted:inserted.iter().map(|&(index,id)|$insertion{index,row:row(id)}).collect(),modified:modified.iter().map(|(id,patch)|$modification{id:*id,patch:patch.clone()}).collect()}
  }
  fn cold(&self,base:&[u64])->Result<Vec<Row>,MutationApplyError>{let list=<$store as Build>::build(base);let out=self.commit_onto(&list,semio_framework_mutation_diff::testing_apply_capability());out.map(|list|rows(&list))}
 }
}}
delta_impl!(VecDelta,VecRemoval,VecInsertion,VecRelocation,VecModification,Vec<Row>);
delta_impl!(PagedDelta,PagedRemoval,PagedInsertion,PagedRelocation,PagedModification,Paged);

fn rows<S:RetainedListStore<Row>>(store:&S)->Vec<Row>{(0..store.len()).map(|at|store.row(at).unwrap().clone()).collect()}
const WIDE:u64=1<<22;
fn observe<T>(op:impl FnOnce()->T)->(T,(usize,usize)){let(result,born,released)=crate::test_allocation::observe_backing(op);(result,(born,released))}
fn source<T:RetireOwned+Sync+'static>(value:T)->FixtureSource<T>{FixtureSource::from_owner(value)}
fn drain<T:RetireOwned>(value:T){let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();while !owner.terminal_is_empty(){let g=grant(owner.next_demand(4096).unwrap());let work=owner.next_computational_work(4096).unwrap();drive(g,work,|effect|owner.step(4096,effect)).result.unwrap();}}
type Owner<S,D>=RetainedDiffOwner<S,D>;
fn preflight<S:Build+RetireOwned+Sync,D:Delta<S>>(owner:&mut Owner<S,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,g:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->RetainedDiffPreflightStep{
 drive_reply::<RetainedDiffPreflightStep,OriginalRetirementFailure>(g,WIDE,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightStep>,recover|if recover{recover_preflight_retained_diff_into(owner,diff,original,post,BODY,WIDE,effect,receiving,reply)}else{preflight_retained_diff_into(owner,diff,original,post,BODY,WIDE,effect,receiving,reply)}).result.unwrap()
}
fn commit<S:Build+RetireOwned+Sync,D:Delta<S>>(owner:&mut Owner<S,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut PostFixture<S>,g:RetainedCloneGrant)->Result<RetainedCloneStep,OriginalRetirementFailure>{
 let(target,handback)=post.access(PagedOneItemPostMode::Mutable).unwrap().mutable_with_handback().unwrap();let mut handback=handback;
 drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,WIDE,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_>,recover|owner.commit_handback_into(diff,original,target,handback.take(),None,BODY,WIDE,effect,reply,recover)).result
}
fn close<S:Build+RetireOwned+Sync,D:Delta<S>>(owner:&mut Owner<S,D>){owner.begin_close();let mut turns=0;while !owner.terminal_is_empty(){turns+=1;let g=grant(owner.close_demand(4096).unwrap());assert!(turns<2_000,"close stalled on {:?}",owner.close_demand(4096));let step=drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,WIDE,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_>,recover|if recover{owner.recover_close_into(4096,effect,reply)}else{owner.close_into(4096,effect,reply)}).result.unwrap();assert!(step.progress().fits(g));}}

struct Outcome{rows:Vec<Row>,refusal:Option<(String,String)>,turns:usize}
fn run<S:Build+RetireOwned+Sync,D:Delta<S>>(base:&[u64],delta:&D,cancel:Option<usize>)->Outcome{
 let diff=source(delta.clone());let before=source(S::build(base));let mut post=PostFixture::new(S::build(base));
 let(mut owner,_)=begin_retained_diff::<S,D>(grant(retained_diff_birth_demand::<S,D>()),&mut None).unwrap().unwrap();
 let mut callback=|_:NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<24,&mut callback);
 let mut turns=0usize;let mut admitted=false;let mut refusal=None;
 loop{
  if cancel==Some(turns){break}
  turns+=1;assert!(turns<200_000,"list diff apply stalled");
  let d=owner.preflight_demand(diff.borrow(),before.borrow(),post.borrow(),BODY,WIDE).unwrap();let g=grant(d);
  for denied in denials(g,d){let step=preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),denied,&mut receiving);assert_eq!(step.progress(),Default::default());assert_eq!(owner.preflight_demand(diff.borrow(),before.borrow(),post.borrow(),BODY,WIDE).unwrap(),d);}
  match preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),g,&mut receiving){
   RetainedDiffPreflightStep::Progress(p)=>assert!(p.fits(g)),
   RetainedDiffPreflightStep::Admitted(p,messages)=>{assert!(p.fits(g));drain(messages);admitted=true;break}
   RetainedDiffPreflightStep::Refused(p,messages)=>{assert!(p.fits(g));assert_eq!(messages.len(),1);refusal=Some((messages[0].code.0.clone(),messages[0].message.clone()));drain(messages);break}
  }
 }
 if admitted{
  loop{
   if cancel==Some(turns){break}
   turns+=1;assert!(turns<200_000,"list diff apply stalled");
   let d=owner.commit_demand(diff.borrow(),before.borrow(),post.mutable_read(),BODY).unwrap();let g=grant(d);
   let snapshot=rows(&*post);
   for denied in denials(g,d){let step=commit(&mut owner,diff.borrow(),before.borrow(),&mut post,denied).unwrap();assert_eq!(step.progress(),Default::default());assert_eq!(rows(&*post),snapshot);assert_eq!(owner.commit_demand(diff.borrow(),before.borrow(),post.mutable_read(),BODY).unwrap(),d);}
   let step=commit(&mut owner,diff.borrow(),before.borrow(),&mut post,g).unwrap();assert!(step.progress().fits(g));
   if matches!(step,RetainedCloneStep::Complete(_)){break}
  }
 }
 close(&mut owner);let(_,heap)=observe(||drop(owner));assert_eq!(heap,(0,0));
 let list=post.into_inner();let out=rows(&list);drain(list);drop(diff);drop(before);
 Outcome{rows:out,refusal,turns}
}
fn full<S:Build+RetireOwned+Sync,D:Delta<S>>(base:&[u64],delta:&D)->Outcome{run::<S,D>(base,delta,None)}
fn matches_cold<S:Build+RetireOwned+Sync,D:Delta<S>>(base:&[u64],delta:&D)->usize{
 let outcome=full::<S,D>(base,delta);
 match delta.cold(base){
  Ok(expected)=>{assert!(outcome.refusal.is_none(),"{delta:?} refused {:?}",outcome.refusal);assert_eq!(outcome.rows,expected,"{delta:?}")}
  Err(error)=>{let(code,message)=outcome.refusal.clone().unwrap_or_else(||panic!("{delta:?} was admitted but cold refused {error:?}"));assert_eq!((code.as_str(),message.as_str()),(error.code.as_str(),error.message.as_str()),"{delta:?}");assert_eq!(outcome.rows,rows(&S::build(base)),"a refusal leaves the list untouched")}
 }
 outcome.turns
}
fn patches(ids:&[u64])->Vec<(u64,Patch)>{ids.iter().enumerate().map(|(k,&id)|(id,if k%2==0{patch(Some("patched"),None)}else{patch(None,Some(vec![7;5]))})).collect()}

fn every_frozen<S:Build+RetireOwned+Sync,D:Delta<S>>(cancelled:bool){
 for(name,base,e,expected)in frozen(){
  let ids=base_ids(&base);let survivors:Vec<u64>=expected.iter().map(|n|id(n)).take(2).collect();
  for modified in [vec![],patches(&survivors)]{
   let delta=D::make(&ids,&e,&modified);
   let turns=matches_cold::<S,D>(&ids,&delta);
   if modified.is_empty(){assert_eq!(full::<S,D>(&ids,&delta).rows.iter().map(|r|r.id).collect::<Vec<_>>(),expected.iter().map(|n|id(n)).collect::<Vec<_>>(),"{name}")}
   if cancelled{for cancel in 0..turns{run::<S,D>(&ids,&delta,Some(cancel));}}
  }
 }
}

/// 🧫️ Every frozen list-plan case, plain and patched, ends in the rows the cold algebra yields on a vector and a paged list.
#[test]
fn frozen_cases_equal_the_cold_algebra_on_vec_and_paged_rows(){every_frozen::<Vec<Row>,VecDelta>(false);every_frozen::<Paged,PagedDelta>(false)}

/// 🛑️ A cancellation before every single turn of every frozen case leaves nothing owned or leaked.
#[test]
fn frozen_cases_cancel_cleanly_before_every_turn_on_vec_and_paged_rows(){every_frozen::<Vec<Row>,VecDelta>(true);every_frozen::<Paged,PagedDelta>(true)}

fn refusals<S:Build+RetireOwned+Sync,D:Delta<S>>(){
 let base=[1,2,3,4];
 let cases=vec![
  D::raw(&[(9,1)],&[],&[],&[]),
  D::raw(&[(2,1),(2,1)],&[],&[],&[]),
  D::raw(&[(2,1)],&[(2,1,0)],&[],&[]),
  D::raw(&[],&[(9,1,0)],&[],&[]),
  D::raw(&[],&[(2,1,0),(2,1,3)],&[],&[]),
  D::raw(&[],&[(1,0,9)],&[],&[]),
  D::raw(&[],&[],&[(9,1000)],&[]),
  D::raw(&[],&[],&[(0,1000),(0,1001)],&[]),
  D::raw(&[],&[],&[(0,2)],&[]),
  D::raw(&[],&[],&[(0,1000),(2,1000)],&[]),
  D::raw(&[],&[],&[],&patches(&[77])),
  D::raw(&[(2,1)],&[],&[],&patches(&[2])),
  D::raw(&[],&[],&[(1,1000)],&patches(&[1000,3])),
 ];
 for delta in &cases{matches_cold::<S,D>(&base,delta);}
}

/// 🚫️ Every refusal carries the cold code and message and leaves the list untouched, on a vector and a paged list.
#[test]
fn refusals_equal_the_cold_algebra_on_vec_and_paged_rows(){refusals::<Vec<Row>,VecDelta>();refusals::<Paged,PagedDelta>()}

/// 🧮️ The sampled small deltas, plain and patched, equal the cold algebra on a vector and a paged list.
#[test]
fn sampled_deltas_equal_the_cold_algebra_on_vec_and_paged_rows(){
 let mut seen=0usize;let mut checked=0usize;
 crate::retained::list_plan::tests::each_small_delta(|base,e|{
  seen+=1;if seen%11!=0||RetainedListPlan::new(e,base.len()).validate().is_err(){return}
  let ids=base_ids(base);let named:Vec<u64>=ids.iter().copied().take(2).collect();
  for modified in [vec![],patches(&named)]{
   matches_cold::<Vec<Row>,VecDelta>(&ids,&VecDelta::make(&ids,e,&modified));
   matches_cold::<Paged,PagedDelta>(&ids,&PagedDelta::make(&ids,e,&modified));
  }
  checked+=1;
 });
 assert!(checked>50,"checked {checked}");
}

#[path="../🪆️nest/🧪️tests/🦀️.rs"] mod nest;
