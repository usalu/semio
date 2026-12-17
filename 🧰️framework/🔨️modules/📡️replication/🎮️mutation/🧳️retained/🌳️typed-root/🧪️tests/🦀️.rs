//! 🌳️ Laws of the typed-root lift on a toy record, a toy wrapper holding `Arc<record>` plus a cache, a toy diff and a toy mutation.
use super::*;
use semio_framework_value::retained_clone::SharedTypedRoot;
use semio_framework_value::retirement::arc_custody::ArcLease;
use std::sync::OnceLock;
use crate::{DiffAlgebra,MutationDiff};

struct Root{typed:Arc<Projection>,cache:OnceLock<Arc<String>>}
impl Root{fn new(typed:Projection)->Self{Self::from_shared_typed(Arc::new(typed))}fn cached(self)->Self{self.cache.set(Arc::new("derived".to_owned())).unwrap();self}}
impl RetireOwned for Root{
 type RetirementCursor=semio_framework_value::retirement_fields_type!(ArcLease<Projection>,Option<ArcLease<String>>);
 fn retirement_seed(self)->Self::RetirementCursor{let Self{typed,cache}=self;semio_framework_value::retirement_fields_seed!(ArcLease::new(typed),cache.into_inner().map(ArcLease::new))}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
impl SharedTypedRoot for Root{
 type Typed=Projection;
 fn typed(&self)->&Projection{&self.typed}
 fn typed_mut(&mut self)->Option<&mut Projection>{if self.cache.get().is_some(){return None}Arc::get_mut(&mut self.typed)}
 fn from_shared_typed(typed:Arc<Projection>)->Self{Self{typed,cache:OnceLock::new()}}
 fn forget_derived(&mut self){self.cache=OnceLock::new()}
}
semio_framework_value::shared_typed_root_projection!(Root);
impl DiffAlgebra<Root> for Diff{fn is_empty(&self)->bool{false}}
impl MutationDiff<Root> for Diff{}
impl Mutation<Root> for Operation{
 type Diff=Diff;const DESCRIPTORS:&'static[MutationLeafDescriptor]=&[];
 fn descriptor(&self)->&'static MutationLeafDescriptor{panic!("retained fixture has no cold descriptor")}
}
crate::typed_root_retained!(Root;diff Diff;mutation Operation);

#[derive(Debug,PartialEq)]
struct Outcome{stage:u8,value:i64,same_buffer:bool,rows:Vec<Operation>,commit_error:bool,cached:bool}
struct Frame<P>{view:fn(&P)->&Projection,cached:fn(&P)->bool}
const PLAIN:Frame<Projection>=Frame{view:|p|p,cached:|_|false};
const LIFTED:Frame<Root>=Frame{view:|r|&r.typed,cached:|r|r.cache.get().is_some()};
fn projection(value:i64)->Projection{Projection{value,untouched:vec![2;256]}}
fn short(g:RetainedCloneGrant)->Vec<RetainedCloneGrant>{
 let mut rows=vec![RetainedCloneGrant{maximum_items:0,..g}];
 if g.maximum_copy_bytes>0{rows.push(RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-1,..g})}
 if g.maximum_capacity_bytes>0{rows.push(RetainedCloneGrant{maximum_capacity_bytes:g.maximum_capacity_bytes-1,..g})}
 if g.maximum_release_bytes>0{rows.push(RetainedCloneGrant{maximum_release_bytes:g.maximum_release_bytes-1,..g})}
 if g.maximum_depth>0{rows.push(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g})}
 rows
}
fn failure<T>(v:&Result<T,OriginalRetirementFailure>,progress:fn(&T)->RetainedCloneProgress)->RetainedCloneProgress{match v{Ok(s)=>progress(s),Err(e)=>e.retained_progress()}}
fn birth_of<P>()->RetainedMutationOwner<P,Operation> where Operation:RetainedMutation<P>+Mutation<P,Diff=Diff>,Diff:RetainedDiff<P>{
 let g=grant(retained_mutation_birth_demand::<P,Operation>());let mut output=None;
 drive(g,UNITS,|e|{let turn=begin_retained_mutation::<P,Operation>(UNITS,e);semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|value|match value{Some((owner,p))=>{output=Some(owner);RetainedCloneStep::Complete(p)},None=>RetainedCloneStep::Progress(Default::default())}).map_err(Into::into),work:turn.work})}).result.unwrap();output.unwrap()
}
fn decide_turn<P:RetireOwned+Sync+'static>(o:&mut RetainedMutationOwner<P,Operation>,m:&FixtureSource<Operation>,p:&FixtureSource<P>,g:RetainedCloneGrant)->RetainedMutationDecisionStep<Diff> where Operation:RetainedMutation<P>+Mutation<P,Diff=Diff>,Diff:RetainedDiff<P>{
 drive_reply(g,UNITS,|v:&Result<RetainedMutationDecisionStep<Diff>,OriginalRetirementFailure>|failure(v,|s|s.progress()),|e,r,recover|if recover{recover_decide_retained_mutation_into(o,m.borrow(),p.borrow(),4096,UNITS,e,r)}else{decide_retained_mutation_into(o,m.borrow(),p.borrow(),4096,UNITS,e,r)}).result.unwrap()
}
fn preflight_turn<P:RetireOwned+Sync+'static>(o:&mut RetainedDiffOwner<P,Diff>,d:&FixtureSource<Diff>,p:&FixtureSource<P>,post:&PostFixture<P>,g:RetainedCloneGrant)->RetainedDiffPreflightStep where Diff:RetainedDiff<P>{
 let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<24,&mut callback);
 drive_reply(g,UNITS,|v:&Result<RetainedDiffPreflightStep,OriginalRetirementFailure>|failure(v,|s|s.progress()),|effect,reply,recover|if recover{recover_preflight_retained_diff_into(o,d.borrow(),p.borrow(),post.borrow(),4096,UNITS,effect,&mut receiving,reply)}else{preflight_retained_diff_into(o,d.borrow(),p.borrow(),post.borrow(),4096,UNITS,effect,&mut receiving,reply)}).result.unwrap()
}
fn inverse_turn<P:RetireOwned+Sync+'static>(o:&mut RetainedMutationOwner<P,Operation>,m:&FixtureSource<Operation>,a:&RetainedDiffAdmission<'_,P,Diff>,g:RetainedCloneGrant)->RetainedMutationInverseStep<Operation> where Operation:RetainedMutation<P>+Mutation<P,Diff=Diff>,Diff:RetainedDiff<P>{
 drive_reply(g,UNITS,|v:&Result<RetainedMutationInverseStep<Operation>,OriginalRetirementFailure>|failure(v,|s|s.progress()),|e,r,recover|if recover{recover_inverse_retained_mutation_into(o,m.borrow(),a,4096,UNITS,e,r)}else{inverse_retained_mutation_into(o,m.borrow(),a,4096,UNITS,e,r)}).result.unwrap()
}
fn commit_turn<P:RetireOwned+Sync+'static>(o:&mut RetainedDiffOwner<P,Diff>,d:&FixtureSource<Diff>,p:&FixtureSource<P>,post:&mut PostFixture<P>,g:RetainedCloneGrant)->Result<RetainedCloneStep,OriginalRetirementFailure> where PostFixture<P>:std::ops::DerefMut<Target=P>,Diff:RetainedDiff<P>{
 drive(g,UNITS,|e|semio_framework_value::RetainedWorkPoll::Complete(commit_retained_diff(o,d.borrow(),p.borrow(),&mut **post,e))).result
}
fn close_diff_of<P>(o:&mut RetainedDiffOwner<P,Diff>) where Diff:RetainedDiff<P>{
 o.begin_close();
 for turn in 0..1000{if o.terminal_is_empty(){return;}let g=grant(o.close_demand(4096).unwrap());drive_reply(g,UNITS,|v:&Result<RetainedCloneStep,OriginalRetirementFailure>|failure(v,|s|s.progress()),|e,r,recover|if recover{o.recover_close_into(4096,e,r)}else{o.close_into(4096,e,r)}).result.unwrap();assert!(turn<999,"diff closure stalled");}
}
fn close_owner_of<P>(o:&mut RetainedMutationOwner<P,Operation>,c:RetainedMutationCloseContext<'_,Operation>) where Operation:RetainedMutation<P>+Mutation<P,Diff=Diff>,Diff:RetainedDiff<P>{
 o.begin_close();
 for turn in 0..10000{if o.terminal_is_empty(){return;}let g=grant(o.close_demand(c,4096).unwrap());drive_reply(g,UNITS,|v:&Result<RetainedCloneStep,OriginalRetirementFailure>|failure(v,|s|s.progress()),|e,r,recover|if recover{o.recover_close_into(c,4096,e,r)}else{o.close_into(c,4096,e,r)}).result.unwrap();assert!(turn<9999,"mutation closure stalled");}
}

fn flow<P:RetireOwned+Sync+'static>(frame:&Frame<P>,original:P,post:P,set:i64,refused:bool,cut:usize)->Outcome where Operation:RetainedMutation<P>+Mutation<P,Diff=Diff>,Diff:RetainedDiff<P>,PostFixture<P>:std::ops::DerefMut<Target=P>{
 let base=(frame.view)(&original).value;
 let mut m=source(Operation{set,refused});let mut p=source(original);let mut post=PostFixture::new(post);
 let pointer=(frame.view)(&*post).untouched.as_ptr();
 let mut o=birth_of::<P>();
 let factory:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default());
 let context=RetainedMutationCloseContext{mutations:&factory};
 let (mut budget,mut stage,mut commit_error,mut rows)=(cut,0u8,false,Vec::new());
 let (mut d,mut apply):(Option<FixtureSource<Diff>>,Option<RetainedDiffOwner<P,Diff>>)=(None,None);
 'run:{
  let diff=loop{
   if budget==0{break 'run;}budget-=1;
   let g=grant(o.decision_demand(m.borrow(),p.borrow(),4096,UNITS).unwrap());
   for denied in short(g){assert_eq!(decide_turn(&mut o,&m,&p,denied).progress(),Default::default());}
   match decide_turn(&mut o,&m,&p,g){
    RetainedMutationDecisionStep::Progress(_)=>{},
    RetainedMutationDecisionStep::Admitted(_,diff,messages)=>{assert!(messages.is_empty());break diff},
    RetainedMutationDecisionStep::Refused(_,messages)=>{assert!(messages.is_empty());stage=9;break 'run;},
   }
  };
  stage=1;d=Some(source(diff));
  let d=d.as_ref().unwrap();
  apply=Some(begin_retained_diff::<P,Diff>(grant(retained_diff_birth_demand::<P,Diff>()),&mut None).unwrap().unwrap().0);
  let apply=apply.as_mut().unwrap();
  loop{
   if budget==0{break 'run;}budget-=1;
   let g=grant(apply.preflight_demand(d.borrow(),p.borrow(),post.borrow(),4096,UNITS).unwrap());
   for denied in short(g){assert_eq!(preflight_turn(apply,d,&p,&post,denied).progress(),Default::default());}
   match preflight_turn(apply,d,&p,&post,g){
    RetainedDiffPreflightStep::Progress(_)=>{},
    RetainedDiffPreflightStep::Admitted(_,messages)=>{assert!(messages.is_empty());break},
    RetainedDiffPreflightStep::Refused(..)=>panic!("lifted fixture unexpectedly refused"),
   }
  }
  stage=2;
  {
   let admission=apply.inverse_admission(d.borrow(),p.borrow()).unwrap();
   loop{
    if budget==0{break 'run;}budget-=1;
    let g=grant(o.inverse_demand(m.borrow(),&admission,4096,UNITS).unwrap());
    for denied in short(g){assert_eq!(inverse_turn(&mut o,&m,&admission,denied).progress(),Default::default());}
    match inverse_turn(&mut o,&m,&admission,g){RetainedMutationInverseStep::Progress(_)=>{},RetainedMutationInverseStep::Ready(_,found)=>{rows=found;break}}
   }
  }
  stage=3;
  loop{
   if budget==0{break 'run;}budget-=1;
   let g=grant(apply.commit_demand(d.borrow(),p.borrow(),post.mutable_read(),4096).unwrap());
   for denied in short(g){assert_eq!(commit_turn(apply,d,&p,&mut post,denied).unwrap().progress(),Default::default());}
   match commit_turn(apply,d,&p,&mut post,g){Ok(RetainedCloneStep::Complete(_))=>break,Ok(RetainedCloneStep::Progress(_))=>{},Err(_)=>{commit_error=true;break 'run;}}
  }
  stage=4;
 }
 let outcome=Outcome{stage,value:(frame.view)(&*post).value,same_buffer:(frame.view)(&*post).untouched.as_ptr()==pointer,rows:rows.clone(),commit_error,cached:(frame.cached)(&*post)};
 if let Some(apply)=apply.as_mut(){close_diff_of(apply);assert!(apply.terminal_is_empty());}
 close_owner_of(&mut o,context);assert!(o.terminal_is_empty());
 if let Some(mut d)=d.take(){close_source(&mut d);}
 close_source(&mut p);close_source(&mut m);
 let mut rows=source(rows);close_source(&mut rows);
 assert_eq!(observe(||drop(apply)).1,(0,0));assert_eq!(observe(||drop(o)).1,(0,0));
 outcome
}

fn corpus()->serde_json::Value{serde_json::from_str(fixture_text!("../../🌳️typed-root/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn plain(base:i64,set:i64,refused:bool,cut:usize)->Outcome{flow(&PLAIN,projection(base),projection(base),set,refused,cut)}
fn lifted(base:i64,set:i64,refused:bool,cut:usize)->Outcome{flow(&LIFTED,Root::new(projection(base)),Root::new(projection(base)),set,refused,cut)}

/// 🧫️ The lifted flow equals the plain typed flow and the portable oracle; the inverse restores the original.
#[test]
fn lifted_flow_equals_plain_typed_flow_and_inverse_restores_original(){
 for case in corpus()["cases"].as_array().unwrap(){
  let(base,set,refused,expected)=(case["base"].as_i64().unwrap(),case["set"].as_i64().unwrap(),case["refused"].as_bool().unwrap(),case["expected"].as_i64().unwrap());
  let plain_run=plain(base,set,refused,usize::MAX);let lifted_run=lifted(base,set,refused,usize::MAX);
  assert_eq!(lifted_run,plain_run,"{}",case["id"]);assert_eq!(lifted_run.value,expected,"{}",case["id"]);assert!(!lifted_run.cached);
  if refused{assert_eq!(lifted_run.stage,9);continue;}
  assert_eq!(lifted_run.stage,4);assert!(lifted_run.same_buffer);assert_eq!(lifted_run.rows,vec![Operation{set:base,refused:false}]);
  let back=lifted(expected,lifted_run.rows[0].set,false,usize::MAX);assert_eq!(back.value,base,"{}",case["id"]);assert_eq!(back,plain(expected,lifted_run.rows[0].set,false,usize::MAX));
 }
}

/// 🛑️ A cancel at every turn closes the lifted owners to empty with the same outcome as the plain record, and the post is untouched before the commit.
#[test]
fn lifted_cancel_at_every_cut_closes_to_empty(){
 let corpus=corpus();let cuts=corpus["cuts"].as_u64().unwrap() as usize;
 for case in corpus["cases"].as_array().unwrap(){
  let(base,set,refused)=(case["base"].as_i64().unwrap(),case["set"].as_i64().unwrap(),case["refused"].as_bool().unwrap());
  for cut in 0..=cuts{let run=lifted(base,set,refused,cut);assert_eq!(run,plain(base,set,refused,cut),"{} cut {cut}",case["id"]);if run.stage<4{assert_eq!(run.value,base);}}
 }
}

/// 🔒️ A shared `Arc` or a filled cache is refused before any write and nothing changes.
#[test]
fn lifted_commit_refuses_a_shared_arc_or_a_filled_cache_before_any_write(){
 let corpus=corpus();let case=&corpus["cases"][0];let(base,set)=(case["base"].as_i64().unwrap(),case["set"].as_i64().unwrap());
 let post=Root::new(projection(base));let keep=Arc::clone(&post.typed);
 let shared=flow(&LIFTED,Root::new(projection(base)),post,set,false,usize::MAX);
 assert!(shared.commit_error);assert_eq!(shared.stage,3);assert_eq!(shared.value,base);assert!(shared.same_buffer);assert_eq!(keep.value,base);
 let filled=flow(&LIFTED,Root::new(projection(base)),Root::new(projection(base)).cached(),set,false,usize::MAX);
 assert!(filled.commit_error);assert_eq!(filled.stage,3);assert_eq!(filled.value,base);assert!(filled.same_buffer);assert!(filled.cached);
}
