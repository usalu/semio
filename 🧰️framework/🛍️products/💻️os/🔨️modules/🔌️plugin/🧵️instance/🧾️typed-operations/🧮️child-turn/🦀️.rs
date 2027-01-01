//! 🧮️ Grant arithmetic, receiving settlement and recipient release of one private child publication turn.

#[path = "../📥️staging/🪆️child-group/🎟️receiving-quote/🦀️.rs"]
mod receiving_quote;
pub use receiving_quote::child_publication_receiving_quote;

use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleFailure,plugin_grant_funds};

/// 🚫️ The invariant fault of one original child step.
pub fn original_failure(detail:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,detail)}
/// 📏️ The demand of moving one child owner header.
pub fn original_header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
/// 📦️ Whether a mutation recipient still holds anything.
pub fn mutation_recipient_is_occupied<T>(mutations:&Vec<T>,pages:bool)->bool{!mutations.is_empty()||pages||(size_of::<T>()!=0&&mutations.capacity()!=0)}
/// ♻️ Releases an empty recipient once the grant covers it.
pub fn release_empty_recipient<T>(recipient:&mut Vec<T>,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,ValueError>{
    if !recipient.is_empty()||recipient.capacity()==0{return Ok(None)}
    let released=recipient.capacity().checked_mul(size_of::<T>()).ok_or_else(||original_failure("original child recipient capacity overflow"))?;
    let demand=RetirementDemand{release_bytes:released,..original_header::<Vec<T>>()};
    if !plugin_grant_funds(demand,grant){return Ok(None)}
    drop(std::mem::take(recipient));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:released,..Default::default()}))
}
/// ⛽️ Bounded work of one child receiving turn. The nested receiver quotes its own ceiling inside the widened scope, so a ceiling near half the fuel can never be funded twice (see `nested_work_ceiling`).
pub const CHILD_RECEIVING_TURN_WORK:u64=262_144;
/// 🧾️ The receiving quote of one child step.
pub fn child_receiving_quote(cx:&StepContext<'_>,demand:RetirementDemand,work:u64)->Result<(semio_framework_value::RetainedCloneGrant,u64),ValueError>{
    let grant=cx.retained_grant();
    let mut quote=semio_framework_job::original_receiving_scope_quote(demand);
    quote.maximum_copy_bytes=quote.maximum_copy_bytes.max(grant.maximum_copy_bytes/2);
    semio_framework_value::invocation_extent(quote,work)
}
/// 🤝️ Settles the receiving scope of one child step.
pub fn settled_original(cx:&mut StepContext<'_>,outcome:Option<semio_framework_job::OriginalNativeReceivingOutcome>,stepped:Option<Result<RetainedCloneProgress,ValueError>>)->Result<RetainedCloneProgress,OriginalTurnFailure>{
    let outcome=outcome.ok_or_else(||original_failure("original child receiving scope produced no outcome"))?;cx.settle_receiving_scope()?;let progress=outcome.retained_progress();
    if outcome.source_refusal.is_some()||outcome.call.is_err(){return Err(OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::NativeSource(outcome)))}
    Ok(stepped.ok_or_else(||original_failure("original child receiving scope lost its step result").with_retained_progress(progress))??)
}
/// 🧹️ Posts one retirement poll into the turn.
pub fn retire_poll(cx:&mut StepContext<'_>,polled:Option<(semio_framework_value::OriginalRetirementPoll,u128)>)->Result<(),OriginalTurnFailure>{
    let Some((poll,performed))=polled else{return Ok(())};
    cx.consume_work(performed);
    let result=semio_plugin_ownership::bounded_ownership::plugin_settle_value(poll);let p=result.as_ref().map(|step|step.progress()).unwrap_or_else(|e|e.retained_progress());
    cx.consume_retained(p)?;result?;Ok(())
}
use semio_plugin_retained_command_operation::typed_operation::{ArtifactApp, ArtifactInstanceOperationOwnerHandle, ChildPublicationFence, MountedChildPublishedReceipt, MountedTypedCommandFullOperation};

/// 📬️ Acknowledges published child receipts under the held operation's original turn.
pub trait ChildReceiptAcknowledgement {
    fn acknowledge_live_child(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8;32], cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure>;
    fn acknowledge_published_artifact(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8;32], current_generation: u64, current_revision: [u8;32], current_incarnation: u64, cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure>;
}
impl<A: ArtifactApp> ChildReceiptAcknowledgement for MountedTypedCommandFullOperation<A> {
    /// 📬️ Delivers an accepted live-parent receipt before its result page; acknowledgement survives retries.
    fn acknowledge_live_child(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8; 32], cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !A::mounted_child_receipt_enabled() { return Ok(true); }
        let Some(ChildPublicationFence::Live(parent)) = self.parent_run_authority else { return Ok(true); };
        if self.page_publication.child_receipt_acknowledged { return Ok(true); }
        let receipt = MountedChildPublishedReceipt { instance_id: self.meta.instance_id, operation: self.operation.operation.0, parent, generation, revision, incarnation: self.document_incarnation.map(|value| value.value()) };
        cx.with_original_retirement(|cx| {
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < std::mem::size_of::<bool>() || grant.maximum_depth == 0 || cx.fuel_remaining() == 0 { return Ok(false); }
            let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - std::mem::size_of::<bool>(), ..grant };
            let fuel = cx.fuel_remaining() - 1;
            let deadline = cx.original_absolute_deadline_us();
            let accepted = cx.with_original_work_loan(fuel, deadline, |cx| cx.with_retained_loan(child, |cx| A::mounted_child_receipt(owner, &receipt, cx)))?;
            if !accepted { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() })?;
            cx.consume_fuel(1);
            self.page_publication.child_receipt_acknowledged = true;
            Ok(true)
        })
    }
    /// 📬️ Delivers both child and legacy artifact receipts before advancing the result page.
    fn acknowledge_published_artifact(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8; 32], current_generation: u64, current_revision: [u8; 32], current_incarnation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.acknowledge_live_child(owner, generation, revision, cx)? { return Ok(false); }
        if !A::mounted_artifact_commit_enabled() { return Ok(true); }
        let incarnation = self.document_incarnation.map(|value| value.value());
        let cancelled = incarnation.is_none() || cx.is_cancelled() || self.user_cancel_requested || self.cancellation_lease.as_ref().is_some_and(|lease| lease.publication_is_cancelled());
        let stale = cancelled || generation != current_generation || revision != current_revision || incarnation.unwrap_or(current_incarnation) != current_incarnation;
        A::mounted_artifact_commit(owner, self.meta.instance_id, self.operation.operation.0, generation, &revision, incarnation, stale, cx)
    }

}

/// ♻️ Returns a paid wake as its own original retirement turn.
pub fn wake_retirement(cx:&mut StepContext<'_>,wake:impl FnOnce(&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>)->Result<Option<semio_plugin_ownership::bounded_ownership::PluginLifecycleStep>,OriginalTurnFailure>{
    let before=cx.retained_progress();let settled=wake(cx)?;
    let progress=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;
    Ok((!settled||progress!=RetainedCloneProgress::default()).then_some(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress)))
}
/// 🎟️ Whether a child receiving unit still fits into the turn: a fresh turn always tries, a partly spent one keeps the receiving scope and one step in reserve.
pub fn child_receiving_unit_fits(spent:RetainedCloneProgress,remaining:RetainedCloneGrant,scope_items:usize)->bool{
    spent==RetainedCloneProgress::default()||remaining.maximum_items>scope_items.saturating_add(4)
}
/// 🧭️ An unfunded child receiving step leaves its owners in place and records the exact demand it waits on, so no operation parks silently.
pub fn unfunded(operation:u64,demand:RetirementDemand,grant:RetainedCloneGrant)->Result<(),PluginLifecycleFailure>{
    semio_plugin_retained_command_operation::typed_operation::note_publication_wait(operation,"the child receiving step demand exceeds the turn grant (copy bytes, capacity bytes, items)",[demand.copy_bytes as u64,demand.capacity_bytes as u64,grant.maximum_items as u64]);
    Ok(())
}

#[cfg(test)]
mod recipient_tests{
    use super::*;
    #[test]
    fn a_partly_spent_turn_keeps_a_reserve_for_the_receiving_scope(){
        let grant=|maximum_items|RetainedCloneGrant{maximum_items,maximum_copy_bytes:1,maximum_capacity_bytes:1,maximum_release_bytes:1,maximum_depth:1};
        let spent=RetainedCloneProgress{copied_items:63,..Default::default()};
        assert!(child_receiving_unit_fits(Default::default(),grant(1),2));
        for (items,fits) in [(1,false),(6,false),(7,true)]{assert_eq!(child_receiving_unit_fits(spent,grant(items),2),fits);}
    }
    #[test]
    fn empty_recipient_releases_only_with_a_complete_original_grant(){
        let mut recipient=Vec::<u64>::with_capacity(3);let capacity=recipient.capacity();let released=capacity*size_of::<u64>();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<Vec<u64>>(),maximum_capacity_bytes:0,maximum_release_bytes:released,maximum_depth:1};let pointer=recipient.as_ptr();
        for short in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant},RetainedCloneGrant{maximum_release_bytes:released-1,..grant}]{assert!(release_empty_recipient(&mut recipient,short).unwrap().is_none());assert_eq!(recipient.capacity(),capacity);assert_eq!(recipient.as_ptr(),pointer);}
        let progress=release_empty_recipient(&mut recipient,grant).unwrap().unwrap();assert_eq!(progress,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<u64>>(),released_bytes:released,..Default::default()});assert_eq!(recipient.capacity(),0);
        let mut occupied=vec![7u64];let pointer=occupied.as_ptr();assert!(release_empty_recipient(&mut occupied,grant).unwrap().is_none());assert_eq!(occupied,[7]);assert_eq!(occupied.as_ptr(),pointer);
    }
}
