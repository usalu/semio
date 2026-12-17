//! 🪆️ A sparse patch field that is itself a list delta applies through a funded child of its host, scanned before any write and closed child first.
use super::super::{Done,Reply,RetainedDiffPreflightAdvance};
use super::super::super::MutationMessage;
use super::super::super::ApplyCapability;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneRef}};

/// 🔎️ One validation turn of a nested delta: more to scan, admitted, or refused with the cold code and message.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedNestScan{Go,Ready,Refuse(&'static str,&'static str)}

/// 🪆️ The funded child a sparse patch hosts for its nested list delta; a host drives scan turns before commit, commit turns after the plain field exchange, and close turns child first.
pub trait RetainedPatchNest<R,P>:Default+Send+'static{
 /// 🏷️ Whether the patch type carries a nested list delta at all.
 const NESTED:bool;
 /// 🩹️ Whether this patch carries the nested delta.
 fn present(patch:&P)->bool;
 /// 🔎️ Validates the nested delta against the nested rows of the original row, one quoted unit per call, without allocating.
 fn scan(&mut self,patch:&P,row:&R)->RetainedNestScan;
 /// 🧹️ Readies the scan for the next patch.
 fn reset_scan(&mut self);
 /// 📏️ Quotes the next turn that lets the nested list itself reproduce a refusal its scan found, so the cold code and message come out funded.
 fn refuse_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>;
 /// 🛑️ Runs that turn; it ends in a refused readiness whose messages `take_messages` hands out.
 fn refuse_turn(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>;
 /// 📨️ Hands out the refusal messages of the nested list.
 fn take_messages(&mut self)->Vec<MutationMessage>;
 /// 📏️ Quotes the next commit turn and its Work; `post` is the row at its final index.
 fn commit_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&R,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>;
 /// 🎬️ Runs the quoted commit turn; `post` is the row at its final index, lent for this turn.
 fn commit_reply<'r>(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&mut R,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>;
 fn commit_requires_original_birth(&self)->bool;
 fn commit_requires_original_control(&self)->bool;
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll;
 /// 🛑️ Stops the child; every later turn is a close turn.
 fn begin_close(&mut self);
 fn close_started(&self)->bool;
 /// 🧹️ Releases a child that began closing with nothing left to close, so no close turn is quoted for it.
 fn release_if_closed(&mut self);
 fn close_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>;
 fn close_reply<'r>(&mut self,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>;
 fn requires_original_birth(&self)->bool;
 fn requires_original_control(&self)->bool;
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll;
 fn terminal_is_empty(&self)->bool;
}

/// 🫥️ The nest of a patch without a nested list delta.
#[derive(Default)]
pub struct NoNest;
fn never()->ValueError{ValueError::invariant("a patch without a nested list delta has no nest turn")}
fn never_poll()->OriginalRetirementPoll{semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(never().into()),work:0})}
impl<R,P> RetainedPatchNest<R,P> for NoNest{
 const NESTED:bool=false;
 fn present(_:&P)->bool{false}
 fn scan(&mut self,_:&P,_:&R)->RetainedNestScan{RetainedNestScan::Ready}
 fn reset_scan(&mut self){}
 fn refuse_demand(&self,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,R>,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError>{Err(never())}
 fn refuse_turn(&mut self,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,R>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{RetainedWorkOutcome{result:Err(never().into()),work:0}}
 fn take_messages(&mut self)->Vec<MutationMessage>{Vec::new()}
 fn commit_demand(&self,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,R>,_:&R,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError>{Err(never())}
 fn commit_reply<'r>(&mut self,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,R>,_:&mut R,_:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{Err(never())}
 fn commit_requires_original_birth(&self)->bool{false}
 fn commit_requires_original_control(&self)->bool{false}
 fn commit_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{never_poll()}
 fn begin_close(&mut self){}
 fn close_started(&self)->bool{true}
 fn release_if_closed(&mut self){}
 fn close_demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Err(never())}
 fn close_reply<'r>(&mut self,_:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{Err(never())}
 fn requires_original_birth(&self)->bool{false}
 fn requires_original_control(&self)->bool{false}
 fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{never_poll()}
 fn terminal_is_empty(&self)->bool{true}
}
