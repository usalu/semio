//! 🌳️ Lifts retained diff and mutation owners from a typed record onto a shared-root wrapper that holds `Arc<T>` plus derived caches.
use super::*;
use std::marker::PhantomData;
use semio_framework_mutation_diff::ApplyCapability;
use semio_framework_value::retained_clone::{SharedTypedRoot,RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,OriginalConstructionPostProof};
use semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl;

/// 🪞️ The typed record the wrapper `W` shares, projected with a stable identity.
pub type Typed<W>=<W as SharedTypedRoot>::Typed;
type Inner<W,D>=<D as RetainedDiff<Typed<W>>>::Apply;
type Prepared<W,M>=<M as RetainedMutation<Typed<W>>>::Preparation;
const ROOT:usize=0x7001;

fn typed_ref<W:SharedTypedRoot>(root:RetainedCloneRef<'_,W>)->RetainedCloneRef<'_,Typed<W>>{root.project(ROOT,W::typed)}
fn unshared<W:SharedTypedRoot>(post:&mut W)->Result<&mut Typed<W>,ValueError>{post.typed_mut().ok_or_else(||ValueError::invariant("typed root write requires an unshared root with empty derived forms"))}
fn refused(error:ValueError)->OriginalRetirementOutcome{RetainedWorkOutcome{result:Err(error.into()),work:0}}

/// 🔺️ Delegates every central diff turn to the typed record's own apply; only the root projection and the exclusive write differ.
/// Writes happen only through [`SharedTypedRoot::typed_mut`], so a shared `Arc` or a filled cache is refused before any write.
/// A committed post then forgets its derived forms, which are empty by that contract and cost no heap.
pub struct TypedRootDiffApply<W:SharedTypedRoot,D:RetainedDiff<Typed<W>>>{inner:Inner<W,D>,root:PhantomData<fn(W)->D>}

impl<W,D> RetainedDiffApply<W,D> for TypedRootDiffApply<W,D> where W:SharedTypedRoot+Send+Sync+'static,D:RetainedDiff<W>+RetainedDiff<Typed<W>>{
 fn new()->Self{Self{inner:Inner::<W,D>::new(),root:PhantomData}}
 fn preflight_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.inner.preflight_demand(diff,typed_ref(original),typed_ref(post),body,maximum_work_units)}
 fn preflight_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.inner.preflight_work_demand(diff,typed_ref(original),typed_ref(post),body,maximum_work_units)}
 fn preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{self.inner.preflight_reply(diff,typed_ref(original),typed_ref(post),body,maximum_work_units,effect,receiving,reply,recover)}
 fn preflight_control_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{self.inner.preflight_control_demand(diff,typed_ref(original),body,maximum_work_units)}
 fn advance_preflight_control(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64,receiving:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{self.inner.advance_preflight_control(diff,typed_ref(original),body,maximum_work_units,receiving)}
 fn pending_preflight_close_demand(&self)->Option<RetirementDemand>{self.inner.pending_preflight_close_demand()}
 fn recover_preflight_close(&mut self,control:&mut NativeRetirementDecodeControl<'_,'_>)->Result<RetainedCloneProgress,ValueError>{self.inner.recover_preflight_close(control)}
 fn take_messages(&mut self)->Vec<MutationMessage>{self.inner.take_messages()}
 fn commit_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:&W,body:usize)->Result<RetirementDemand,ValueError>{self.inner.commit_demand(diff,typed_ref(original),post.typed(),body)}
 fn commit_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:&W,body:usize)->Result<u64,ValueError>{self.inner.commit_work_demand(diff,typed_ref(original),post.typed(),body)}
 fn commit(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:&mut W,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability)->OriginalRetirementOutcome{
  let typed=match unshared(post){Ok(typed)=>typed,Err(error)=>return refused(error)};
  let outcome=self.inner.commit(diff,typed_ref(original),typed,effect,capability);post.forget_derived();outcome
 }
 fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{self.inner.commit_post_demand()}
 fn commit_post_pending(&self)->bool{self.inner.commit_post_pending()}
 fn acknowledge_commit_post(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:&mut W,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,recover:bool)->Result<RetainedCloneProgress,ValueError>{self.inner.acknowledge_commit_post(diff,typed_ref(original),unshared(post)?,proof,effect,recover)}
 fn commit_requires_reply(&self)->bool{self.inner.commit_requires_reply()}
 fn commit_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:&mut W,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let done=self.inner.commit_reply(diff,typed_ref(original),unshared(post)?,body,maximum_work_units,effect,capability,reply,recover);post.forget_derived();done
 }
 fn commit_requires_original_birth(&self)->bool{self.inner.commit_requires_original_birth()}
 fn commit_requires_original_control(&self)->bool{self.inner.commit_requires_original_control()}
 fn commit_original_birth_step(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.inner.commit_original_birth_step(loan,grant)}
 fn commit_original_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,W>,post:&mut W,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let done=self.inner.commit_original_reply(diff,typed_ref(original),unshared(post)?,loan,body,maximum_work_units,effect,capability,reply,recover);post.forget_derived();done
 }
 fn begin_close(&mut self){self.inner.begin_close()}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.inner.close_demand(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.inner.close_work_demand(body)}
 fn requires_original_birth(&self)->bool{self.inner.requires_original_birth()}
 fn requires_original_control(&self)->bool{self.inner.requires_original_control()}
 fn close_original_birth_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.inner.close_original_birth_demand(body)}
 fn close_original_birth_step(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.inner.close_original_birth_step(loan,grant)}
 fn close_reply<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.inner.close_reply(original,body,effect,reply,recover)}
 fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()}
}

/// 🧳️ Delegates decision, inverse and closure to the typed record's own preparation; the original is projected, the diff and issuer pass through.
pub struct TypedRootMutationPreparation<W:SharedTypedRoot,M:RetainedMutation<Typed<W>>>{inner:Prepared<W,M>,root:PhantomData<fn(W)->M>}

impl<W,M> RetainedMutationPreparation<W,M> for TypedRootMutationPreparation<W,M> where W:SharedTypedRoot+Send+Sync+'static,M:RetainedMutation<W>+RetainedMutation<Typed<W>>+Mutation<Typed<W>,Diff=<M as Mutation<W>>::Diff>{
 fn new()->Self{Self{inner:Prepared::<W,M>::new(),root:PhantomData}}
 fn birth_work()->Result<u64,ValueError>{Prepared::<W,M>::birth_work()}
 fn decision_demand(&self,mutation:RetainedCloneRef<'_,M>,original:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.inner.decision_demand(mutation,typed_ref(original),body,maximum_work_units)}
 fn decision_work_demand(&self,mutation:RetainedCloneRef<'_,M>,original:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.inner.decision_work_demand(mutation,typed_ref(original),body,maximum_work_units)}
 fn decide_reply<'r>(&mut self,mutation:RetainedCloneRef<'_,M>,original:RetainedCloneRef<'_,W>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.inner.decide_reply(mutation,typed_ref(original),body,maximum_work_units,effect,reply,recover)}
 fn take_decision(&mut self)->RetainedMutationDecision<<M as Mutation<W>>::Diff>{self.inner.take_decision()}
 fn inverse_demand(&self,mutation:RetainedCloneRef<'_,M>,original:RetainedCloneRef<'_,W>,diff:RetainedCloneRef<'_,<M as Mutation<W>>::Diff>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.inner.inverse_demand(mutation,typed_ref(original),diff,body,maximum_work_units)}
 fn inverse_work_demand(&self,mutation:RetainedCloneRef<'_,M>,original:RetainedCloneRef<'_,W>,diff:RetainedCloneRef<'_,<M as Mutation<W>>::Diff>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.inner.inverse_work_demand(mutation,typed_ref(original),diff,body,maximum_work_units)}
 fn inverse_reply<'r>(&mut self,mutation:RetainedCloneRef<'_,M>,original:RetainedCloneRef<'_,W>,diff:RetainedCloneRef<'_,<M as Mutation<W>>::Diff>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.inner.inverse_reply(mutation,typed_ref(original),diff,body,maximum_work_units,effect,reply,recover)}
 fn take_inverse(&mut self)->Vec<M>{self.inner.take_inverse()}
 fn begin_close(&mut self){self.inner.begin_close()}
 fn close_started(&self)->bool{self.inner.close_started()}
 fn begin_close_demand(&self)->RetirementDemand{self.inner.begin_close_demand()}
 fn begin_close_work_demand(&self)->u64{self.inner.begin_close_work_demand()}
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{self.inner.begin_close_paid(effect)}
 fn close_demand(&self,context:RetainedMutationCloseContext<'_,M>,body:usize)->Result<RetirementDemand,ValueError>{self.inner.close_demand(context,body)}
 fn close_work_demand(&self,context:RetainedMutationCloseContext<'_,M>,body:usize)->Result<u64,ValueError>{self.inner.close_work_demand(context,body)}
 fn requires_original_birth(&self)->bool{self.inner.requires_original_birth()}
 fn requires_original_control(&self)->bool{self.inner.requires_original_control()}
 fn close_original_birth_step(&mut self,loan:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.inner.close_original_birth_step(loan,grant)}
 fn close_reply<'r>(&mut self,context:RetainedMutationCloseContext<'_,M>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.inner.close_reply(context,original,body,effect,reply,recover)}
 fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()}
}

/// 🪄️ Emits the two local impls per dimension that coherence forbids as blankets: `typed_root_retained!(Root; diff D; mutation M)`.
#[macro_export]
macro_rules! typed_root_retained{
 ($root:ty;diff $diff:ty;mutation $mutation:ty)=>{
  impl $crate::retained::RetainedDiff<$root> for $diff{type Apply=$crate::retained::typed_root::TypedRootDiffApply<$root,$diff>;}
  impl $crate::retained::RetainedMutation<$root> for $mutation{type Preparation=$crate::retained::typed_root::TypedRootMutationPreparation<$root,$mutation>;}
 };
}
