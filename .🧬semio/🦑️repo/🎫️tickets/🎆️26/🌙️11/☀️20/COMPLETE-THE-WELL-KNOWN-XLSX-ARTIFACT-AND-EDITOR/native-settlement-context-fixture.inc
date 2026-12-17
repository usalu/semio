extern crate self as semio_framework_job_receiving;
extern crate self as semio_framework_value_control_contract;
extern crate self as semio_framework_value_retained_clone;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct G { maximum_items: usize, maximum_copy_bytes: usize, maximum_capacity_bytes: usize, maximum_release_bytes: usize, maximum_depth: usize }
#[derive(Clone, Copy, Default, Debug)]
pub struct RetirementDemand { copy_bytes: usize, capacity_bytes: usize, release_bytes: usize, depth: usize }
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct P { copied_items: usize, copied_bytes: usize }
impl P { fn checked_add(self, second: Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items+second.copied_items,copied_bytes:self.copied_bytes+second.copied_bytes})} }
pub fn retained_delta(a:P,b:P)->P{P{copied_items:a.copied_items.saturating_sub(b.copied_items),copied_bytes:a.copied_bytes.saturating_sub(b.copied_bytes)}}
pub fn retained_clone_grant_admits(g:G,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ValueError(&'static str, P);
impl ValueError {
 fn invariant(s:&'static str)->Self{Self(s,P::default())}
 fn retained_progress(&self)->P{self.1}
 fn with_retained_progress(self,p:P)->Self{Self(self.0,p)}
}
type Failure=ValueError;
pub enum RetainedCloneStep{Complete(P)}
impl RetainedCloneStep{fn progress(&self)->P{match self{Self::Complete(p)=>*p}}}
pub struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u128}
pub struct Outcome{call:Result<(),ValueError>,source_refusal:Option<ValueError>}
pub const ORIGINAL_INVOCATION_WORK:u64=1;
pub fn invocation_extent(mut g:G,w:u64)->Result<(G,u64),ValueError>{g.maximum_copy_bytes+=3;Ok((g,w+1))}
pub struct RetainedAllocationEffect<'a>{work:&'a mut u128, owner:u64}
impl RetainedAllocationEffect<'_>{fn performed_boundary(&self)->u128{*self.work}fn performed_since(&self,start:u128)->Result<u128,ValueError>{Ok(*self.work-start)}}
struct Native{owner:u64,work:u128}
impl Native{
 fn with_effect_reported<R>(&mut self,_:G,_:u64,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
  let mut work=0;
  let mut effect=RetainedAllocationEffect{work:&mut work,owner:self.owner};
  let value=f(self,&mut effect);
  self.work+=work+1;
  Ok(Some((value,work+1)))
 }
 fn with_original_effect_reported<R>(&mut self,_:RetirementDemand,w:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{self.with_effect_reported(G::default(),w,|_,e|f(e))}
}
enum Operation<'a>{Recover(&'a mut dyn FnMut(&mut Native,G,u64)->Result<(),ValueError>)}
pub struct StepContext<'a>{native:&'a mut Native,retiring:bool,available:bool,offered:Option<G>,posted:P,independent:Option<ValueError>}
impl StepContext<'_>{
 fn native_retirement_quote(d:RetirementDemand,w:u64)->(G,u64){(G{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth},w)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn quote_floor(g:G)->G{g}
 fn with_native_receiving_exact(
  &mut self, out:&mut Option<Outcome>, quote:(G,u64),f:impl FnOnce(&mut Native,G)->Result<(),ValueError>,
 )->Result<bool,Failure>{
  if !self.available{return Ok(false)}
  self.offered=Some(quote.0);
  *out=Some(Outcome{call:f(self.native,quote.0),source_refusal:self.independent});
  Ok(true)
 }
 fn original_receiving_outcome_exact(&mut self,out:&mut Option<Outcome>,quote:Option<(G,u64)>,_:G,operation:Operation<'_>,exact:bool,_:Option<()>,_:Option<()>)->Result<bool,Failure>{
  assert!(exact);
  let quote=quote.unwrap();
  let Operation::Recover(run)=operation;
  self.with_native_receiving_exact(out,quote,|native,grant|run(native,grant,quote.1))
 }
 fn receiving_issued_grant(&self)->Option<G>{self.offered}
 fn receiving_child_progress(&self)->P{P{copied_items:1,copied_bytes:2}}
 fn consume_receiving_retained(&mut self,_:G,p:P)->Result<(),ValueError>{self.posted=p;Ok(())}
}

include!("../../native-settlement-context.inc");

#[test]
fn active_and_retirement_use_the_same_owner_and_post_once() {
 let mut native=Native{owner:53,work:0};
 for retiring in [false,true] {
  let mut cx=StepContext{native:&mut native,retiring,available:true,offered:None,posted:P::default(),independent:None};
  let mut output=None;
  let demand=RetirementDemand{depth:1,copy_bytes:7,..Default::default()};
  assert!(cx.with_native_settlement(&mut output,demand,1,|effect|{
   assert_eq!(effect.owner,53);
   *effect.work+=1;
   RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(P{copied_items:1,copied_bytes:7})),work:1}
  }).unwrap());
  assert!(output.unwrap().call.is_ok());
  assert_eq!(cx.posted,P{copied_items:1,copied_bytes:7});
 }
 assert_eq!(native.work,4);
}

#[test]
fn funded_error_and_independent_source_refusal_survive_and_short_turn_does_not_run() {
 let mut native=Native{owner:53,work:0};
 let source=ValueError::invariant("source");
 let child=ValueError::invariant("child");
 let mut cx=StepContext{native:&mut native,retiring:false,available:false,offered:None,posted:P::default(),independent:Some(source)};
 let mut output=None;
 let demand=RetirementDemand{depth:1,copy_bytes:7,..Default::default()};
 assert!(!cx.with_native_settlement(&mut output,demand,1,|_|panic!("unfunded body")).unwrap());
 assert!(output.is_none());
 assert_eq!(cx.native.work,0);
 cx.available=true;
 assert!(cx.with_native_settlement(&mut output,demand,1,|effect|{
  *effect.work+=1;
  RetainedWorkOutcome{result:Err(child),work:1}
 }).unwrap());
 let report=output.unwrap();
 assert_eq!(report.call,Err(child));
 assert_eq!(report.source_refusal,Some(source));
 assert_eq!(cx.native.work,2);
}
