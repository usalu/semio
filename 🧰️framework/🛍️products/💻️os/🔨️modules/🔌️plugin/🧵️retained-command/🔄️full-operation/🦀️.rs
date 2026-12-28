//! 🔄️ Mounted typed command full operations and their job.
/// 🎟️ Lends the mounted caller’s work budget to an identity encoder across asynchronous publication steps.
pub struct MountedIdentityWork<'w>(pub &'w mut semio_framework_job::NativeEncoderWork);
impl semio_os_kernel::os_vcs::io::binary::entity_identity::control::IdentityWorkLender for MountedIdentityWork<'_> {
    fn lend(&mut self, control: &mut semio_framework_value::NativeEncodeControl<'_>, operation: &mut dyn FnMut(&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(), semio_framework_value::ValueError>) -> Result<(), semio_framework_value::ValueError> {
        self.0.lend(control, |control| operation(control))
    }
}

/// 🧮️ Posts the Work a lent identity scope performed to the turn when the scope ends, however it ends.
struct ForwardedIdentityWorkSettlement<'turn, 'step> {
    context: &'turn mut semio_framework_job::StepContext<'step>,
    work: semio_framework_job::NativeEncoderWork,
}

impl Drop for ForwardedIdentityWorkSettlement<'_, '_> {
    fn drop(&mut self) {
        self.context.consume_fuel(self.work.performed());
    }
}

/// 🤲️ Runs `operation` on the caller's forwarded identity under the current turn's Work: the identity borrows the turn's fuel, deadline and cancellation for the scope and the Work its hops performed is charged back to `cx` when the scope ends. The identity keeps its original receipt and observer; one that already carries a Work lender or is not forwarded is refused.
pub async fn with_forwarded_identity_work<R>(
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    cx: &mut semio_framework_job::StepContext<'_>,
    operation: impl AsyncFnOnce(&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> R,
) -> Result<R, semio_framework_value::ValueError> {
    let work = cx.native_encoder_work();
    let mut settlement = ForwardedIdentityWorkSettlement { context: cx, work };
    identity.with_forwarded_work_lender(Box::new(MountedIdentityWork(&mut settlement.work)), operation).await
}

/// 🎟️ Runs `operation` under an authoring identity admitted here, with the turn's Work lent to it. The identity a guest
/// turn is handed holds no Work loan, so whatever authors through it is refused; this one works for any caller.
pub async fn with_turn_identity<R>(
    cx: &mut semio_framework_job::StepContext<'_>,
    operation: impl AsyncFnOnce(&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> R,
) -> Result<R, semio_framework_value::ValueError> {
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, Observer};

    let mut admit = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let receipt = semio_framework_value::NativeEncodeControl::new(cx.retained_grant().maximum_capacity_bytes, &mut admit).pause().map_err(|(error, _)| error)?;
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let work = cx.native_encoder_work();
    let mut settlement = ForwardedIdentityWorkSettlement { context: cx, work };
    let mut identity = EntityIdentityAuthority::resume(receipt, &mut observer as &mut Observer<'_>).with_work_lender(Box::new(MountedIdentityWork(&mut settlement.work)));
    Ok(operation(&mut identity).await)
}

/// 🧭️ Why one publication unit could not advance: a static cause, the `phase` of the settlement that waited and the `resource` of its quote that was short (both empty when the cause says it all), and the three figures it was measured against. A funding shortfall reads `[stage, demand, grant]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublicationWait { pub cause: &'static str, pub phase: &'static str, pub resource: &'static str, pub have: [u64; 3] }

impl PublicationWait {
    /// 📏️ A funding shortfall: `resource` of `phase` was short, `demand` quoted against the `grant` available.
    pub fn shortfall(cause: &'static str, phase: &'static str, resource: &'static str, demand: u64, grant: u64) -> Self { Self { cause, phase, resource, have: [0, demand, grant] } }

    /// 🎚️ The same wait observed at settlement `stage`.
    pub fn at_stage(mut self, stage: u64) -> Self { self.have[0] = stage; self }
}

impl std::fmt::Display for PublicationWait {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.phase.is_empty() && self.resource.is_empty() { write!(f, "{} {:?}", self.cause, self.have) } else { write!(f, "{} [phase '{}', short of {}; stage, demand, grant] {:?}", self.cause, self.phase, self.resource, self.have) }
    }
}

/// 🧭️ How one tool settlement unit ended: the settlement is `Complete`, it `Advanced` (a funded step ran and the next unit continues it), or it is `Waiting` on a named cause no step could run for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolSettlementUnit { Complete, Advanced, Waiting(PublicationWait) }

thread_local! { static LAST_PUBLICATION_WAIT: std::cell::Cell<Option<(u64, PublicationWait)>> = const { std::cell::Cell::new(None) }; }

/// 🔭️ Watched operations remembered at once; the oldest go first.
const WATCHED_OPERATIONS: usize = 1024;

thread_local! { static WATCHED: std::cell::RefCell<std::collections::VecDeque<(u32, u64, bool)>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) }; }

/// 👁️ Asks to learn whether `operation` of `instance` ends without publishing its result.
pub fn watch_operation(instance: u32, operation: u64) {
    WATCHED.with_borrow_mut(|watched| {
        if watched.len() == WATCHED_OPERATIONS { watched.pop_front(); }
        watched.push_back((instance, operation, false));
    });
}

/// ✅️ Stops watching an operation whose whole result was published.
pub fn operation_published(instance: u32, operation: u64) {
    WATCHED.with_borrow_mut(|watched| watched.retain(|row| (row.0, row.1) != (instance, operation)));
}

/// 🪦️ Notes that the mounted owner of `operation` was released; `true` when a watcher now learns it published nothing.
pub fn operation_retired(instance: u32, operation: u64) -> bool {
    WATCHED.with_borrow_mut(|watched| watched.iter_mut().find(|row| (row.0, row.1) == (instance, operation)).map(|row| row.2 = true).is_some())
}

/// 📭️ Whether a watched operation ended without publishing: cancelled, faulted or torn down.
pub fn operation_ended_unpublished(instance: u32, operation: u64) -> bool {
    WATCHED.with_borrow(|watched| watched.contains(&(instance, operation, true)))
}

#[cfg(test)]
mod watched_operation_tests {
    use super::{operation_ended_unpublished, operation_published, operation_retired, watch_operation};

    #[test]
    fn only_a_watched_operation_that_published_nothing_is_reported() {
        for operation in [1, 2] {
            watch_operation(u32::MAX, operation);
            assert!(!operation_ended_unpublished(u32::MAX, operation));
        }
        operation_published(u32::MAX, 1);
        assert!(!operation_retired(u32::MAX, 1) && !operation_retired(u32::MAX, 3));
        assert!(operation_retired(u32::MAX, 2) && operation_ended_unpublished(u32::MAX, 2));
        assert!(!operation_ended_unpublished(u32::MAX, 1) && !operation_ended_unpublished(u32::MAX - 1, 2));
    }
}

type WorkerStepDiagnostic = (
    u32,
    u64,
    &'static str,
    Option<semio_framework_job_worker::WorkerJobPoll>,
    u64,
    Option<RetainedCloneProgress>,
    bool,
    Option<u64>,
);

thread_local! {
    static LAST_WORKER_STEP: std::cell::Cell<Option<WorkerStepDiagnostic>> = const { std::cell::Cell::new(None) };
}

fn worker_step_diagnostic(instance: u32, operation: u64) -> String {
    LAST_WORKER_STEP.with(|slot| {
        let Some((_, _, stage, poll, work, receipt, outcome, ended)) = slot.get().filter(|row| row.0 == instance && row.1 == operation) else {
            return String::from("none");
        };
        format!("stage={stage} poll={poll:?} work={work} receipt={receipt:?} outcome={outcome} ended_us={ended:?}")
    })
}

/// 🧭️ Records the cause the latest publication unit of `operation` waited on, so a stall names it instead of staying silent.
pub fn note_publication_wait(operation: u64, cause: &'static str, have: [u64; 3]) {
    note_publication_unit_wait(operation, PublicationWait { cause, phase: "", resource: "", have });
}

/// 🧭️ Records a typed wait the settlement itself named for `operation`.
pub fn note_publication_unit_wait(operation: u64, wait: PublicationWait) {
    LAST_PUBLICATION_WAIT.with(|slot| slot.set(Some((operation, wait))));
}

/// 🧭️ Forgets the cause recorded for `operation`, so the next unit's silence is detectable.
pub fn clear_publication_wait(operation: u64) {
    LAST_PUBLICATION_WAIT.with(|slot| if slot.get().is_some_and(|(id, _)| id == operation) { slot.set(None) });
}

/// 🧭️ Reads the cause last recorded for `operation`, if any.
pub fn last_publication_wait(operation: u64) -> Option<PublicationWait> {
    LAST_PUBLICATION_WAIT.with(|slot| slot.get().filter(|(id, _)| *id == operation).map(|(_, wait)| wait))
}

pub use semio_plugin_result_page::{result_page_wire,pending_result_page};
#[path="📃️mounted/🦀️.rs"]
mod mounted_page;
pub use mounted_page::{MountedPagePublication,MountedUiCopy};
use semio_plugin_operation::{ToolCancellationLeaseRetirement, original_lease_cursor_admit, original_lease_cursor_release};
use semio_framework_value::retirement::controlled::ControlledRetirement;
pub(crate) use semio_framework_actor::typed_operation_diagnostics as diagnostic_publication;
use semio_framework_value::DslValue;
use semio_framework::{Fault, FaultCode, FaultOrigin};
#[cfg(any(test, feature = "artifact-app-testing"))]
use serde_json::Value;
#[cfg(any(test, feature = "artifact-app-testing"))]
use store::Mutation;
use semio_framework_value::{RetirementDemand, ValueError};
/// 🪙️ A mounted close action records its single actual effect as one unit of independent CPU.
fn retired(cx:&mut semio_framework_job::StepContext<'_>,demand:RetirementDemand,advance:impl FnOnce(semio_framework_value::RetainedCloneGrant)->Result<semio_framework_value::RetainedCloneStep,ValueError>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{semio_framework_job::close_original_retained_step(cx,demand,|grant|semio_framework_value::RetainedWorkOutcome{result:advance(grant),work:1})}
use semio_plugin_job::original_steps::{adopted,built,retired_poll,unbuilt};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_composition_publication::ChildPublicationResultV1;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_emission::ChildEmit;
use semio_plugin_ownership::bounded_ownership::{plugin_grant_funds, plugin_retirement_fault, plugin_turn_admitted};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_plugin_decl_media::ArtifactOutputChunks;
use semio_plugin_decl_app::tool_contract::ArtifactReservedToolJob;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use semio_plugin_composition_publication::MountedWorkerFaultCapture;
use semio_plugin_composition_publication::PendingArtifactStorePublication;
use semio_plugin_composition_publication::PendingChildGroupPublication;
use semio_plugin_composition_publication::PendingChildGroupPublicationPhase;
use semio_plugin_composition_publication::advance_original_fault_capture;
use semio_plugin_composition_publication::original_fault_capture_demands;
use semio_plugin_composition_publication::original_reserved_arc_frame_bytes;
use semio_plugin_operation::ToolCancellationHandle;
use semio_plugin_operation::ToolCancellationLease;
use semio_plugin_decl_tool_records::ArtifactBoundedToolFault;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletion;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue;
use semio_plugin_decl_app::tool_contract::ArtifactToolPublicationLane;
use semio_plugin_decl_tool_records::ArtifactToolRawInput;
use semio_plugin_decl_tool_records::TYPED_OPERATION_FAULT_PAGE_BYTES;
use semio_plugin_decl_app::tool_contract::TypedOperationResultLane;
#[path="📃️mounted/🖼️view-retirement/🦀️.rs"]
mod view_retirement;
use semio_plugin_job::TypedOperationResultPage;
use semio_plugin_job::TypedOperationResultToken;
#[cfg(test)]
use semio_plugin_decl_emission::Emit;



#[doc(hidden)]
/// 🧭️ The original tool publication advances one retained semantic stage at a time.
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum OriginalToolSettlementStage{Capture,Plain,Scrub,Typing,Complete}

#[derive(Debug,semio_framework_value::RetireOwned)]
pub struct OriginalPublicationFailure{pub inner:semio_plugin_composition_publication::group::member_publication_failure::OriginalMemberPublicationFailure}
impl OriginalPublicationFailure{pub fn new(source:store::VcsError,effects:RetainedCloneProgress,receipt_refusal:Option<ValueError>)->Self{Self{inner:semio_plugin_composition_publication::group::member_publication_failure::OriginalMemberPublicationFailure{source,effects,receipt_refusal}}}}
impl semio_framework_job::OriginalDomainFailure for OriginalPublicationFailure{
    fn domain_code(&self)->&str{match &self.inner.source{store::VcsError::Rejected{messages,..} if !messages.is_empty()=>&*messages.iter().max_by_key(|message|message.level).expect("a rejection carries a message").code.0,store::VcsError::TransactionOpen{..}=>"toolTransaction.open",store::VcsError::UnknownTransaction(_)=>"toolTransaction.unknown",store::VcsError::HistoryFull{..}=>"history.full",store::VcsError::TooLarge{..}=>"mutation.too-large",store::VcsError::EditNotApplied{..}=>"history.edit-not-applied",store::VcsError::RedoNotShown{..}=>"history.redo-not-shown",_=>"member.publication"}}
    fn domain_message(&self)->&str{semio_framework_job::OriginalDomainFailure::domain_message(&self.inner)}
    fn domain_retained_progress(&self)->RetainedCloneProgress{self.inner.effects}
}
impl semio_framework_job::OriginalDomainProjection for OriginalPublicationFailure{
    fn projection_identity(&self)->usize{semio_framework_job::OriginalDomainProjection::projection_identity(&self.inner)}
    fn projection_view(&self,path:&[usize])->Result<semio_framework_job::OriginalDomainView<'_>,ValueError>{semio_framework_job::OriginalDomainProjection::projection_view(&self.inner,path)}
    fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{semio_framework_job::OriginalDomainProjection::projection_key(&self.inner,path,index)}
}

#[derive(Default)]
pub struct PublicationFailureCustody{
    pub original:Option<OriginalPublicationFailure>,
    pub reservation:Option<semio_framework_job::OriginalDomainReservation<OriginalPublicationFailure>>,
    pub retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<OriginalPublicationFailure>>,
}
impl PublicationFailureCustody{
    pub fn terminal_is_empty(&self)->bool{self.original.is_none()&&self.reservation.is_none()&&self.retirement.is_none()}
    pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(place)=self.reservation.as_ref(){return place.retirement_demands(body)}semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.original,&self.retirement,body)}
    pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome{let grant=effect.grant();if let Some(place)=self.reservation.as_mut(){let turn=semio_plugin_ownership::bounded_ownership::plugin_poll_outcome(place.close_step(grant.maximum_copy_bytes,effect));if place.terminal_is_empty(){self.reservation=None}return turn}semio_plugin_ownership::bounded_ownership::plugin_poll_outcome(semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.original,&mut self.retirement,effect))}
}

/// 🛑️ An abandoned publication only retires and never prepares again, so any retained refusal is final; a live one is final only for kinds no retry changes.
fn refusal_has_no_retry_path(kind: semio_framework_value::ValueRefusalKind, abandoned: bool) -> bool {
    abandoned || matches!(kind, semio_framework_value::ValueRefusalKind::UnsupportedOwner | semio_framework_value::ValueRefusalKind::InvariantViolated)
}

#[cfg(test)]
mod publication_failure_tests{
    use super::*;
    use semio_framework_value::ValueRefusalKind as Kind;
    #[test]
    fn an_abandoned_publication_refusal_is_final_for_every_kind_and_a_live_one_only_for_structural_kinds(){
        for kind in [Kind::WorkLimit,Kind::Canceled,Kind::OwnershipLimit,Kind::AllocationFailed,Kind::DepthLimit]{
            assert!(refusal_has_no_retry_path(kind,true));
            assert!(!refusal_has_no_retry_path(kind,false));
        }
        for kind in [Kind::UnsupportedOwner,Kind::InvariantViolated]{
            assert!(refusal_has_no_retry_path(kind,false));
            assert!(refusal_has_no_retry_path(kind,true));
        }
    }

    fn identity_work_context<'a>(sequence:&'a mut u64,progress:&'a mut RetainedCloneProgress,fuel:u64)->semio_framework_job::StepContext<'a>{
        semio_framework_job::StepContext::new(semio_framework_job::OperationId(44804),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(fuel,u64::MAX,stock()),semio_framework_job::root_cancel_token(),||Some(0),sequence,progress)
    }
    fn block_on<F:std::future::Future>(future:F)->F::Output{
        let mut future=std::pin::pin!(future);let mut context=std::task::Context::from_waker(std::task::Waker::noop());
        loop{if let std::task::Poll::Ready(result)=future.as_mut().poll(&mut context){return result}}
    }
    #[test]
    fn forwarded_identity_work_refuses_a_native_receipt_and_spends_no_fuel(){
        use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority,Observer};
        let(mut sequence,mut progress)=(0,RetainedCloneProgress::default());let mut cx=identity_work_context(&mut sequence,&mut progress,1000);
        let mut observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|true;
        let mut identity=EntityIdentityAuthority::new(4096,&mut observer as &mut Observer<'_>).unwrap();
        let refusal=block_on(with_forwarded_identity_work(&mut identity,&mut cx,async|_|())).unwrap_err();
        assert_eq!(refusal.kind,Kind::UnsupportedOwner);
        assert_eq!(cx.fuel_remaining(),1000);
    }
    #[test]
    fn forwarded_identity_work_refuses_a_second_lender(){
        use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority,Observer};
        let(mut sequence,mut progress)=(0,RetainedCloneProgress::default());let mut cx=identity_work_context(&mut sequence,&mut progress,1000);
        let mut lent=cx.native_encoder_work();
        let mut observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|true;
        let mut identity=EntityIdentityAuthority::new(4096,&mut observer as &mut Observer<'_>).unwrap().with_work_lender(Box::new(MountedIdentityWork(&mut lent)));
        let refusal=block_on(with_forwarded_identity_work(&mut identity,&mut cx,async|_|())).unwrap_err();
        assert_eq!(refusal.kind,Kind::InvariantViolated);
        assert_eq!(cx.fuel_remaining(),1000);
    }
    use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation,OriginalTurnFailure};
    const BODY:usize=2048;
    fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096}}
    fn fixture()->(OriginalJobFixtureCaller,OriginalJobDecodeOwner){(OriginalJobFixtureCaller::admit(OperationId(44803),Generation(1),stock(),||Some(1),u64::MAX,1<<20),OriginalJobDecodeOwner::empty())}
    fn quote(custody:&PublicationFailureCustody)->RetainedCloneGrant{semio_plugin_ownership::bounded_ownership::plugin_demand_grant(custody.close_demands(BODY).unwrap())}
    fn step(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,custody:&mut PublicationFailureCustody,grant:RetainedCloneGrant)->Result<(),OriginalTurnFailure>{let demand=custody.close_demands(BODY).unwrap();caller.turn_with_decoder(grant,decoder,|cx|cx.with_original_retirement(|cx|{semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_framework_value::RetainedWorkPoll::Complete(custody.close_step(effect)))?;Ok(())}))}
    fn drain(custody:&mut PublicationFailureCustody,caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){for _ in 0..10000{if custody.terminal_is_empty(){return}let grant=quote(custody);step(caller,decoder,custody,grant).unwrap();}panic!("publication failure did not reach its terminal-empty witness")}
    fn finish(mut caller:OriginalJobFixtureCaller,mut decoder:OriginalJobDecodeOwner){for _ in 0..10000{if decoder.terminal_is_empty(){break}let demand=decoder.retirement_demands(BODY).unwrap();caller.turn(semio_plugin_ownership::bounded_ownership::plugin_demand_grant(demand),|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}assert!(decoder.terminal_is_empty());caller.retire(stock());}
    #[test]
    fn publication_failure_preserves_specific_store_codes(){
        use semio_framework_job::OriginalDomainFailure;
        for (source,code) in [(store::VcsError::EditNotApplied{edit_id:"e".into()},"history.edit-not-applied"),(store::VcsError::RedoNotShown{edit_id:"e".into()},"history.redo-not-shown"),(store::VcsError::TransactionOpen{transaction_id:"t".into()},"toolTransaction.open"),(store::VcsError::UnknownTransaction("t".into()),"toolTransaction.unknown"),(store::VcsError::HistoryFull{capacity:2},"history.full"),(store::VcsError::TooLarge{rows:3,capacity:2},"mutation.too-large")]{let owner=OriginalPublicationFailure::new(source,Default::default(),None);assert_eq!(owner.domain_code(),code);let mut custody=PublicationFailureCustody{original:Some(owner),..Default::default()};let(mut caller,mut decoder)=fixture();drain(&mut custody,&mut caller,&mut decoder);finish(caller,decoder);assert!(custody.terminal_is_empty());}
    }
    #[test]
    fn rejected_publication_preserves_the_original_code_and_notice_through_custody(){
        use semio_framework_job::OriginalDomainFailure;
        let source=store::VcsError::Rejected{policy:semio_os_kernel::MergePolicy::Vigilant,messages:vec![semio_os_kernel::MutationMessage::error("mutation.target-mismatch","Every aperture point must lie in the original host surface plane.")]};
        let owner=OriginalPublicationFailure::new(source,Default::default(),None);
        assert_eq!(owner.domain_code(),"mutation.target-mismatch");assert_eq!(owner.domain_message(),"Every aperture point must lie in the original host surface plane.");
        let mut custody=PublicationFailureCustody{original:Some(owner),..Default::default()};let(mut caller,mut decoder)=fixture();let funded=quote(&custody);step(&mut caller,&mut decoder,&mut custody,RetainedCloneGrant{maximum_items:0,..funded}).unwrap();assert!(!custody.terminal_is_empty());drain(&mut custody,&mut caller,&mut decoder);finish(caller,decoder);assert!(custody.terminal_is_empty());
    }
    #[test]
    fn worker_continuation_fault_carries_its_cause(){
        let failure=semio_framework_job::OriginalTurnFailure::from(ValueError::invariant("operand has no solid"));
        let fault=worker_continuation_fault(Some(&failure));
        assert_eq!(fault.code.0,WORKER_CONTINUATION_FAULT_CODE);
        assert!(fault.message.contains("operand has no solid"),"{}",fault.message);
        assert!(fault.message.contains("InvariantViolated"),"{}",fault.message);
        let authored=semio_framework_job::OriginalTurnFailure::from(Fault::new(FaultOrigin::Framework,FaultCode::new("cad.none"),"nothing selected"));
        assert!(worker_continuation_cause(Some(&authored)).contains("nothing selected"));
        assert!(worker_continuation_cause(None).contains("without a cause"));
        let wire=ArtifactBoundedToolFault::from_fault(&fault);
        assert!(String::from_utf8_lossy(&wire.bytes[..wire.len]).contains("operand has no solid"));
    }
    #[test]
    fn retained_publication_failure_drains_under_original_grants(){
        let effects=RetainedCloneProgress{copied_items:1,copied_bytes:7,..Default::default()};
        let mut owner=PublicationFailureCustody{original:Some(OriginalPublicationFailure{inner:semio_plugin_composition_publication::group::member_publication_failure::OriginalMemberPublicationFailure{source:store::VcsError::NativeEncoding(ValueError::invariant("original value refusal").with_retained_progress(effects)),effects,receipt_refusal:Some(ValueError::invariant("original receipt refusal"))}}),..Default::default()};
        let(mut caller,mut decoder)=fixture();let funded=quote(&owner);
        step(&mut caller,&mut decoder,&mut owner,RetainedCloneGrant{maximum_items:0,..funded}).unwrap();assert!(!owner.terminal_is_empty());
        drain(&mut owner,&mut caller,&mut decoder);finish(caller,decoder);
    }
}

/// 🏷️ The code of a worker continuation no author gave a fault for.
pub const WORKER_CONTINUATION_FAULT_CODE:&str="interactive-job.worker-continuation";
/// 🔎️ The cause an unauthored worker continuation names: `code: message` of its primary failure, so a refusal tells the person and the console what went wrong instead of its bare code.
pub fn worker_continuation_cause(failure:Option<&semio_framework_job::OriginalTurnFailure>)->String{
    failure.map_or_else(||"typed operation worker step returned a continuation without a cause".to_owned(),|failure|match &failure.primary{semio_framework_job::OriginalTurnPrimary::Fault(fault)=>format!("{:?}: {}",fault.code,fault.message),semio_framework_job::OriginalTurnPrimary::Value(error)=>format!("{:?}: {}",error.kind,error.message),other=>format!("{other:?}")})
}
/// 🧯️ The framework fault of an unauthored worker continuation: its message is {@link worker_continuation_cause}.
pub fn worker_continuation_fault(failure:Option<&semio_framework_job::OriginalTurnFailure>)->Fault{
    Fault::new(FaultOrigin::Framework,FaultCode::new(WORKER_CONTINUATION_FAULT_CODE),worker_continuation_cause(failure))
}

pub struct MountedTypedCommandFullOperation<A: ArtifactApp> {
    pub verb: String,
    pub meta: ActionMeta,
    pub operation: semio_framework_job::Operation,
    pub mounted_origin: Option<semio_framework::kernel::MountedUiActionOrigin>,
    pub source_identity:semio_framework_job::OriginalSourceBinding,
    pub original_emission_caller:Option<semio_framework_job::OriginalCallerSourceLoan>,
    pub original_emission_decoder:Option<(semio_framework_value::retained_clone::NativeAllocationIdentity,u64)>,
    pub original_emission_body:Option<usize>,
    pub document_incarnation: Option<semio_plugin_decl_views::CapturedDocumentIncarnation>,
    /// 🌱️ Incarnation minted by this operation’s acknowledged genesis commit.
    pub genesis_committed_incarnation: Option<u64>,
    /// 🗄️ Incarnation minted by this operation’s acknowledged archive commit.
    pub archive_committed_incarnation: Option<u64>,
    pub canonical_revision: [u8; 32],
    pub artifact_generation: u64,
    pub config_generation: u64,
    pub draft_generation: u64,
    pub presence_generation: u64,
    pub transient_generation: u64,
    pub window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,
    pub window_transient_authority: Option<semio_plugin_window_transient::window_transient::WindowTransientAuthority>,
    pub publication_lanes: &'static [ArtifactToolPublicationLane],
    /// 🔒️ The admitted tool's exact execution contract, which bounds each worker step to `max_work_units_per_step` work units and `max_step_micros` microseconds; a completed-output mount never runs a worker and retains none.
    pub contract: Option<semio_framework::ToolExecutionContract>,
    pub session: Option<semio_framework_job_worker::MountedWorkerJobSession<semio_framework::ErasedToolJob>>,
    pub session_rejected: Option<semio_plugin_ownership::reserved_job_session::RefusedWorkerSource<semio_framework::ErasedToolJob>>,
    pub producer_source: Option<semio_framework::action_bus::OriginalToolSourceBinding>,
    pub producer_request: Option<semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobRequest<A>>,
    pub producer_request_retirement: Option<ControlledRetirement<semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobRequest<A>>>,
    pub original_read_wake: Option<semio_plugin_decl_original_read::DocumentOriginalReadWake>,
    pub original_read_wake_retirement: Option<ControlledRetirement<semio_plugin_decl_original_read::DocumentOriginalReadWake>>,
    pub reserved_producer: Option<ArtifactReservedToolJob>,
    pub reserved_construction: semio_framework::action_bus::ResidentConstruction<semio_framework::action_bus::ErasedToolJob>,
    pub completion: Option<ArtifactToolCompletion<A>>,
    pub completion_retirement:Option<ControlledRetirement<ArtifactToolCompletion<A>>>,
    pub publication_retirement:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    pub output_retirement:Option<ControlledRetirement<ArtifactOutputChunks>>,
    pub raw_input: Option<ArtifactToolRawInput>,
    pub output_chunks: Option<ArtifactOutputChunks>,
    pub cancellation_lease: Option<ToolCancellationLease>,
    pub identity: Option<semio_framework_value::native_encoding::NativeEncodeContinuation>,
    pub identity_progress: semio_framework_value::native_encoding::NativeEncodeProgress,
    pub worker_semantic_pending: bool,
    pub worker_outcome_pending: bool,
    pub worker_fault_capture: Option<MountedWorkerFaultCapture>,
    pub terminal_seen: bool,
    pub worker_resume_pending: bool,
    pub publication: Option<ArtifactToolCompletionValue<A>>,
    pub tool_stage:OriginalToolSettlementStage,
    pub tool_press_result:Option<bool>,
    pub pending_artifact_publication: Option<PendingArtifactStorePublication<A>>,
    pub publication_failure: PublicationFailureCustody,
    pub pending_stream_abort:Option<Box<semio_os_store_engine_replay::abort::OriginalStreamAbort<A::Snapshot,A::Mutation>>>,
    pub stream_abort_resident:semio_os_store_engine_replay::OriginalReplayResident,
    pub stream_abort_completed:bool,
    pub pending_publication_outcome:PendingPublicationOutcome,
    pub pending_window_config_receipt:Option<store::os_store::presence::LaneItemReceipt>,
    pub cancellation_retirement:Option<Box<ToolCancellationLeaseRetirement>>,
    pub pending_child_publication: Option<PendingChildGroupPublication<A>>,
    pub owned_child_group: Option<u64>,
    pub owned_child_committed: bool,
    pub owned_child_result_pending: bool,
    pub retain_composed_result: bool,
    pub admission_generation: u64,
    pub committed_witness: Option<Box<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>>,
    pub captured_child_content: Option<semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<ChildContentView>>,
    pub captured_child_content_generation: u64,
    pub page_publication:MountedPagePublication,
    pub result_page: Option<TypedOperationResultPage>,
    pub diagnostics: Option<diagnostic_publication::OperationDiagnosticPublication>,
    pub result_page_presented: bool,
    pub result_sequence: u32,
    /// 🧮️ The publication ladder's OWN monotone progress: how many publication units actually
    /// moved this operation's pending store publication, counted by the store's checkpoint
    /// rather than by the unit having been spent. A healthy ladder that folds one mutation per
    /// unit raises it on every unit; an owner that cannot advance never raises it at all, even when its stage and ownership flags are unchanged.
    pub publication_progress: u64,
    /// 🧮️ The last checkpoint the pending publication answered with, so a unit that repeats it
    /// verbatim is recognised as no movement at all instead of as progress.
    pub publication_checkpoint: Option<store::os_store::one_item::ArtifactStoreOneItemCheckpoint>,
    pub publication_ownership_progress: Option<(RetainedCloneGrant,RetainedCloneProgress)>,
    pub original_retirement_receipt: Option<(RetainedCloneGrant,RetainedCloneProgress)>,
    pub publication_recovery_scope: Option<semio_framework_job::OriginalNativeReceivingOutcome<Result<(),semio_framework_value::OriginalReceivingPrimary>>>,
    pub actor_capture: Option<ControlledRetirement<semio_framework_value::SharedUtf8>>,
    pub actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture,
    /// 🩺️ Consecutive publication attempts without movement in this operation.
    pub publication_stall_streak: u64,
    pub ui_pending: bool,
    pub progress: Option<u64>,
    pub progress_pending: bool,
    pub user_cancel_requested: bool,
    pub published_artifact: bool,
    pub published_config: bool,
    /// 🪟 The per-window config lane published. A `View` whose only durable emission is this lane
    /// is session view state, and [`Self::record_settled_typed_operation_command`] leaves it out
    /// of the artifact command history — the same exception [`Self::dispatch_emit_inner`] makes.
    pub published_window_config: bool,
    pub command_logged: bool,
    pub interaction_revalidated: bool,
    /// 🚦️ An ordinary (neither latest-wins nor gesture) typed command: its start is serialized per instance behind the previous ordinary command's publication.
    pub ordinary_serial: bool,
    pub terminal_fault: Option<ArtifactBoundedToolFault>,
    pub retained_close_fault: Option<Fault>,
    pub retained_close_fault_retirement:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    pub retained_close_fault_refusal:Option<ValueError>,
    pub stage: MountedTypedCommandFullOperationStage,
}

impl<A:ArtifactApp> MountedTypedCommandFullOperation<A>{
 /// 🪃️ Original streamed aborts need their real Store while returning retained replay reads.
 /// 🪃️ True while the abort owner or its birth resident still holds original custody.
 pub fn stream_abort_open(&self)->bool{self.pending_stream_abort.is_some()||!self.stream_abort_resident.terminal_is_empty()}
 pub fn stream_abort_close_demands(&self,store:&store::ConfigStore<A::Snapshot,A::Mutation>,body:usize)->Result<RetirementDemand,ValueError>{let Some(owner)=self.pending_stream_abort.as_ref()else{return Ok(if self.stream_abort_resident.terminal_is_empty(){Default::default()}else{self.stream_abort_resident.close_demands(body)})};if owner.terminal_is_empty(){if !self.stream_abort_resident.terminal_is_empty(){return Ok(self.stream_abort_resident.close_demands(body))}Ok(semio_os_store_engine_replay::abort::OriginalStreamAbort::<A::Snapshot,A::Mutation>::boxed_release_demands())}else{owner.close_demands(store,body)}}
 /// ♻️ Contextual retirement drains the actual abort before the mounted generic frame can close.
 pub fn close_stream_abort(&mut self,store:&mut store::ConfigStore<A::Snapshot,A::Mutation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{let Some(owner)=self.pending_stream_abort.as_mut()else{if self.stream_abort_resident.terminal_is_empty(){return Ok(true)}self.stream_abort_resident.close_step(cx)?;return Ok(false)};if !owner.terminal_is_empty(){owner.close_step(store,cx)?;return Ok(false)}if !self.stream_abort_resident.terminal_is_empty(){self.stream_abort_resident.close_step(cx)?;return Ok(false)}let d=semio_os_store_engine_replay::abort::OriginalStreamAbort::<A::Snapshot,A::Mutation>::boxed_release_demands();retired(cx,d,|_|{self.pending_stream_abort=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;Ok(self.pending_stream_abort.is_none())}
 /// 📏️ Quotes the actual fixed mounted header and original input transfers before admission.
 pub fn original_frame_release_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Box<Self>>(),release_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 /// 📐️ Fresh boxed placement writes the fixed header once and moves original field headers.
 pub fn original_emission_birth_demands()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>()+2*size_of::<semio_plugin_job::original_emission::OriginalEmissionInput<A>>()+size_of::<semio_framework_job::OriginalCallerSourceLoan>()+size_of::<semio_framework_job::OriginalSourceBinding>()+2*size_of::<Box<Self>>()+size_of::<ToolCancellationLease>(),capacity_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub fn lease_retirement_ready(&self)->bool{self.stage==MountedTypedCommandFullOperationStage::Retiring&&self.session.is_none()&&self.producer_request.is_none()&&self.producer_request_retirement.is_none()&&self.session_rejected.is_none()&&!self.worker_semantic_pending&&!self.worker_outcome_pending&&self.worker_fault_capture.is_none()&&self.publication.is_none()&&self.publication_retirement.is_none()&&self.pending_artifact_publication.is_none()&&self.publication_recovery_scope.is_none()&&self.original_read_wake.is_none()&&self.original_read_wake_retirement.is_none()&&self.publication_failure.terminal_is_empty()&&self.pending_stream_abort.is_none()&&self.stream_abort_resident.terminal_is_empty()&&!self.pending_publication_outcome.pending()&&self.pending_child_publication.is_none()&&self.owned_child_group.is_none()&&self.captured_child_content.is_none()&&self.result_page.is_none()&&self.page_publication.terminal_is_empty()&&!self.page_publication.witness_abandon_receipt_pending&&self.pending_window_config_receipt.is_none()&&self.raw_input.is_none()&&self.output_chunks.is_none()&&self.output_retirement.is_none()&&self.reserved_producer.is_none()&&self.completion.is_none()&&self.completion_retirement.is_none()&&self.meta.view_state.is_none()&&self.original_emission_caller.is_none()&&self.window_config_authority.is_none()&&self.window_transient_authority.is_none()&&self.actor_capture.is_none()&&self.actor_capture_pending.terminal_is_empty()&&self.verb.capacity()==0&&!self.meta.actor.has_owner()&&self.retained_close_fault.is_none()&&(self.cancellation_lease.is_some()||self.cancellation_retirement.is_some())}
 pub fn lease_retirement_demands(&self,canonical:&ToolCancellationHandle,body:usize)->Result<RetirementDemand,ValueError>{if let Some(owner)=self.cancellation_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{release_bytes:size_of::<ToolCancellationLeaseRetirement>(),depth:1,..Default::default()})}else{owner.retirement_demands(canonical,body)};}Ok(RetirementDemand{copy_bytes:size_of::<ToolCancellationLease>(),capacity_bytes:size_of::<ToolCancellationLeaseRetirement>(),depth:1,..Default::default()})}
 pub fn lease_retirement_work_demand(&self,body:usize)->Result<u64,ValueError>{if let Some(owner)=self.cancellation_retirement.as_ref(){if !owner.terminal_is_empty(){return owner.retirement_work_demand(body)}}Ok(u64::from(self.cancellation_lease.is_some()||self.cancellation_retirement.is_some()))}
 /// 🧾️ Names the first owner of the granted publication retirement, in the order of [`Self::granted_retirement_step`], including the unreturned receipts that make it answer silent empty progress.
 pub fn granted_retirement_blocker(&self)->&'static str{
  if self.publication_ownership_progress.is_some(){return "its unreturned preparation receipt"}
  if self.original_retirement_receipt.is_some(){return "its unreturned retirement receipt"}
  if !self.publication_failure.terminal_is_empty(){return "its publication failure"}
  if !self.actor_capture_pending.terminal_is_empty()||self.actor_capture.is_some(){return "its actor capture"}
  if self.reserved_producer.is_some(){return "its reserved producer close"}
  if self.raw_input.is_some(){return "its raw input page lease held by a job clone"}
  if self.pending_artifact_publication.is_some(){return "its pending artifact publication"}
  if self.pending_child_publication.is_some(){return "its pending child publication"}
  if self.publication_retirement.is_some(){return "its publication retirement"}
  if self.publication.is_some(){return "its unretired publication value"}
  if self.completion_retirement.is_some(){return "its completion cell, still aliased by a job clone"}
  if let Some(completion)=self.completion.as_ref(){return if completion.inner.strong_count()!=1{"its completion cell, still aliased by a job clone"}else{"its completion cell, solely owned"}}
  if self.output_retirement.is_some(){return "its output chunks, still aliased by a job clone"}
  if self.output_chunks.is_some(){return "its output chunks"}
  "nothing: its granted retirement is complete"
 }
 /// 🧬️ Reports the completion cell's alias count and which owners of this operation could still hold a clone of it, so one diagnostic line names the holder of every alias beyond the operation's own.
 pub fn completion_holders(&self)->String{
  let count=self.completion.as_ref().map(|completion|completion.inner.strong_count());
  let retiring=self.completion_retirement.as_ref();let retiring_strong=retiring.and_then(|owner|owner.original()).map(|completion|completion.inner.strong_count());
  format!("last_exit=[{}] worker=[{}] retiring_strong={retiring_strong:?} retiring_untouched={:?} retiring_demand={:?} completion_strong={count:?} own={} retiring_own={} job_request={} refused_job={} refused_pending={} session={} producer_retirement={} foreign_aliases={} admission_phases={:?}",self.last_retire_exit(),worker_step_diagnostic(self.meta.instance_id,self.operation.operation.0),retiring.map(|owner|owner.original_is_untouched()),retiring.map(|owner|owner.next_demand(0).ok()),self.completion.is_some(),self.completion_retirement.is_some(),self.producer_request.is_some(),self.session_rejected.as_ref().is_some_and(|source|source.job().is_some()),self.session_rejected.as_ref().is_some_and(|source|source.admission_pending()),self.session.is_some(),self.producer_request_retirement.is_some(),count.map_or(0,|count|count.saturating_sub(1)),self.session_rejected.as_ref().map(|source|source.admission_phases()))
 }
 /// 🔎️ Names the first owner that still keeps this operation from retiring, in the exact order [`Self::retirement_step`] closes them, so a retiring operation that answers silent empty progress is typed in the diagnostics.
 pub fn retirement_blocker(&self)->&'static str{
  if self.stage!=MountedTypedCommandFullOperationStage::Retiring{return "the operation is not retiring yet"}
  if self.result_page_retirement_pending(){return "its result page retirement"}
  if !self.page_publication.terminal_is_empty(){return "its page publication close"}
  if self.committed_witness.is_some(){return "its committed witness close"}
  if self.result_page.is_some(){return "an unacknowledged result page"}
  if self.close_fault_pending(){return "its close fault"}
  if self.worker_retirement_pending(){return "its worker session, producer or refused admission"}
  if self.diagnostics.is_some(){return "its diagnostics publication"}
  if self.pending_window_config_receipt.is_some(){return "its window config receipt"}
  if self.granted_retirement_ready()&&self.granted_retirement_pending(){return self.granted_retirement_blocker()}
  if self.publication_retirement.is_none()&&(self.meta.view_state.is_some()||self.window_config_authority.is_some()||self.window_transient_authority.is_some()){return "its snapshot read lease return"}
  if self.captured_child_content.is_some(){return "its captured child content"}
  if self.pending_publication_outcome.pending()||self.pending_publication_outcome.report.is_some(){return "its publication outcome"}
  if self.verb.capacity()!=0||self.meta.actor.has_owner(){return "its verb or actor text"}
  if self.original_emission_caller.is_some(){return "its original emission caller"}
  if self.lease_retirement_ready(){return "its cancellation lease, which still occupies the cancellation registry"}
  if self.terminal_is_empty(){return "nothing: only its slot release remains"}
  "an owner the retirement order does not name"
 }
 pub fn lease_retirement_step(&mut self,canonical:&ToolCancellationHandle,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementOutcome{
  let grant=effect.grant();let mut work=0;let result=(||{
   if self.cancellation_lease.is_none()&&self.cancellation_retirement.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}
   let demand=self.lease_retirement_demands(canonical,grant.maximum_copy_bytes)?;if !plugin_grant_funds(demand,grant)||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   if let Some(owner)=self.cancellation_retirement.as_mut(){if owner.terminal_is_empty(){work=1;return Ok(RetainedCloneStep::Progress(original_lease_cursor_release(&mut self.cancellation_retirement,grant)?))}let turn=semio_plugin_ownership::bounded_ownership::plugin_poll_outcome(owner.close_step(canonical,effect));work=turn.work;return turn.result.map_err(Into::into)}
   work=1;let(owner,progress)=original_lease_cursor_admit(&mut self.cancellation_lease,grant)?;self.cancellation_retirement=owner;Ok(RetainedCloneStep::Progress(progress))
  })();semio_framework_value::RetainedWorkOutcome{result,work}
 }
}

include!("../🪟️mounted/♻️frontier/🦀️.rs");


/// 🪢️ Returns the worker's original cancellation ancestor alias against the lease root the operation still owns, since that root can never become unique while the operation retains it.
fn return_session_cancel_alias(session: &semio_framework_job_worker::MountedWorkerJobSession<semio_framework::ErasedToolJob>, lease: &Option<ToolCancellationLease>, cx: &mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Option<Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure>> {
    let lease = lease.as_ref()?;
    matches!(session.has_original_cancel_alias_witness(lease.cancel_token()), Ok(true)).then(|| match match cx.with_original_effect(grant, |_, effect| session.return_original_cancel_alias_step(lease.cancel_token(), effect)) { Ok(Some((turn, _))) => turn.result, Ok(None) => Ok(None), Err(error) => return Err(error.into()) } {
        Ok(Some(step)) => Ok(PluginLifecycleStep::Progress(step.progress())),
        Ok(None) | Err(semio_framework_job_worker::WorkerJobDemandError::Contention(_)) => Ok(PluginLifecycleStep::AwaitingInput { reason: "typed operation original cancellation alias awaits its issuing root" }),
        Err(semio_framework_job_worker::WorkerJobDemandError::Refused(error)) => Err(error.into()),
    })
}

/// 📏️ The smallest batch that shows its own progress while it saves.
const BATCH_PROGRESS_MINIMUM_MUTATIONS: u64 = 64;

impl<A: ArtifactApp> MountedTypedCommandFullOperation<A> {
    /// 🚨️ The retained refusal of an owner that has no retirement path or broke an invariant: neither a preparation that was refused at birth nor a refused fault close can ever succeed on retry, so the operation would otherwise stay pending without a word.
    pub fn retained_structural_refusal(&self) -> Option<String> {
        if let Some(fault) = self.retained_close_fault.as_ref() {
            return Some(format!("retains its original close fault: {}: {}", fault.code.0, fault.message));
        }
        let refusal = self.pending_artifact_publication.as_ref().and_then(|publication| publication.preparation_refusal()).or(self.retained_close_fault_refusal.as_ref())?;
        matches!(refusal.kind,semio_framework_value::ValueRefusalKind::UnsupportedOwner|semio_framework_value::ValueRefusalKind::InvariantViolated).then(|| format!("is refused by its owner without a retry path: {refusal}"))
    }

    /// 🛑️ The deterministic refusal of a live preparation: its owner refused it for a reason no retry can change, so the publication unit faults the operation at once instead of advancing it into the stall ceiling. A closing owner without a retained cause is the acknowledged publication retiring (its store published and the host acknowledged it), never a refusal.
    pub fn deterministic_preparation_refusal(&self) -> Option<String> {
        if !self.publication_failure.terminal_is_empty() { return None }
        let pending = self.pending_artifact_publication.as_ref()?;
        let abandoned = pending.is_abandoned();
        match pending.preparation_refusal() {
            Some(refusal) if refusal_has_no_retry_path(refusal.kind, abandoned) => Some(format!("is refused by its owner without a retry path: {refusal}")),
            None if abandoned => pending.fault().map(|fault| format!("abandoned its pending publication: {fault}")),
            _ => None,
        }
    }

    /// 🎭️ Yields the actual actor capture receipt before admitting any durable mutation input.
    pub fn admit_actor_capture(&mut self,grant:RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.actor_capture.is_some()&&self.actor_capture_pending.terminal_is_empty(){return Ok(false)}
        let op=self.operation.operation.0;cx.with_retained_loan(grant,|same|{if same.should_yield()||same.is_cancelled(){note_publication_wait(op,"the actor capture yielded or was cancelled (fuel, cancelled, retained items)",[same.fuel_remaining(),u64::from(same.is_cancelled()),same.retained_grant().maximum_items as u64]);return Ok(true)}let turn=self.actor_capture_pending.advance(&self.meta.actor,&mut self.actor_capture,same.retained_grant());semio_framework_job::receive_original_retained_work(same,turn)?;Ok(true)})
    }

    /// 📶️ Folded and admitted mutations of the batched document publication this operation is saving; `None` once it
    /// published and for a gesture small enough to save at once.
    pub fn batch_progress(&self) -> Option<(u64, u64)> {
        let Some(PendingArtifactStorePublication::Artifact(publication)) = self.pending_artifact_publication.as_ref().filter(|_| !self.published_artifact) else { return None };
        let total = publication.admitted_items() as u64;
        (total >= BATCH_PROGRESS_MINIMUM_MUTATIONS).then(|| (u64::from(publication.progress().cursor).min(total), total))
    }

    /// 🧮️ Records an advanced Store checkpoint or an accepted physical preparation receipt.
    pub fn note_publication_progress(&mut self, checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint, ownership: RetainedCloneProgress) {
        if let Some((_, total)) = self.batch_progress() {
            let step = |cursor: u32| u64::from(cursor) * 20 / total;
            self.progress_pending |= self.publication_checkpoint.is_none_or(|previous| step(previous.cursor) != step(checkpoint.cursor));
        }
        if self.publication_checkpoint != Some(checkpoint) || ownership != RetainedCloneProgress::default() {
            self.publication_checkpoint = Some(checkpoint);
            self.publication_progress = self.publication_progress.saturating_add(1);
        } else {
            note_publication_wait(self.operation.operation.0, "the store checkpoint did not advance (publication progress, copied items, copied bytes)", [self.publication_progress, ownership.copied_items as u64, ownership.copied_bytes as u64]);
        }
    }

    /// 📬️ Reports the checked-out completed projection without acknowledging its descriptor.
    pub fn projection_payload_ready(&self, cx: &semio_framework_job::StepContext<'_>) -> bool {
        self.verb == semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID && self.source_identity.matches(cx) && !self.user_cancel_requested && !cx.is_cancelled() && self.worker_semantic_pending && !self.worker_outcome_pending && self.session.as_ref().is_some_and(|session| matches!(session.checked_out_outcome(), Ok(Some(semio_framework_job::JobOutcomeView::Complete { output: Some(_), .. }))))
    }

    /// 📦️ Receives the projection's original completed pages before its worker outcome is acknowledged.
    pub fn take_projection_payload(&mut self, output: &mut Option<semio_framework_job::RetainedJobPayload>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.verb != semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID || !self.source_identity.matches(cx) || self.user_cancel_requested || cx.is_cancelled() || !self.worker_semantic_pending || self.worker_outcome_pending || output.is_some() { return Err(ValueError::invariant("projection result recipient changed its original mounted operation").into()); }
        let demand = RetirementDemand { copy_bytes: 3 * size_of::<bool>(), depth: 1, ..Default::default() };
        let mut grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth == 0 { return Ok(false); }
        grant.maximum_items -= 1; grant.maximum_copy_bytes -= demand.copy_bytes;
        let session = self.session.as_mut().ok_or_else(|| ValueError::invariant("projection result lost its checked-out worker"))?;
        if !cx.with_retained_loan(grant, |same| session.take_checked_out_completed_payload(output, same))? { return Ok(false); }
        self.terminal_seen = true; self.worker_semantic_pending = false; self.worker_outcome_pending = true;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
        Ok(true)
    }

    /// 🚫️ A rejected worker admission never ran the job, so no completion value will ever
    /// arrive: publication would spin on `completion.take() == None` for as long as the host
    /// keeps advancing it. The operation is terminal the moment its session is refused —
    /// cancel the lease so the next publication unit mints the exact fault page.
    pub fn drive_worker_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        semio_framework_job::StepLedger::clear_silent_gate();
        self.validate_original_producer_source(cx)?;
        if self.stage != MountedTypedCommandFullOperationStage::Worker {return Ok(PluginLifecycleStep::Blocked{reason:"typed command awaits its bounded revision-validated publication or ACK turn"});}
        if !self.source_identity.matches(cx){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"mounted worker requires its original source identity independently of its registry record").into())}
        if (self.producer_request.is_some()||self.original_reserved_producer_pending())&&!self.user_cancel_requested&&!self.terminal_seen&&!cx.is_cancelled(){return self.drive_original_producer(cx);}
        let grant=cx.retained_grant();let demand=if cx.is_cancelled()&&(self.original_producer_pending()||self.session_rejected.as_ref().is_some_and(|source|source.admission_pending())){self.worker_retirement_demands(grant.maximum_copy_bytes)?}else{self.worker_step_demands(grant.maximum_copy_bytes)?};
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant|{
            let step=(||->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
        if self.stage != MountedTypedCommandFullOperationStage::Worker {return Ok(PluginLifecycleStep::Blocked{reason:"typed command awaits its bounded revision-validated publication or ACK turn"});}
        if grant.maximum_items==0||grant.maximum_depth==0{return Ok(PluginLifecycleStep::Progress(Default::default()));}
        let contract=self.contract.ok_or_else(||plugin_sdk_fault("typed operation worker requires its admitted execution contract"))?;
        if self.original_producer_pending(){return self.retire_original_producer(cx,grant);}
        if let Some(rejected)=self.session_rejected.as_mut(){
            if rejected.terminal_is_empty()&&self.session.is_some(){let before=cx.retained_progress();semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::retire_empty(&mut self.session_rejected,cx)?;return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?));}
            if rejected.admission_pending()&&!cx.is_cancelled()&&!self.user_cancel_requested&&!self.terminal_seen{
                let config=semio_framework_job_worker_authority::BatchDriveConfig{retained:grant,site:"plugin_framework_reserved_route",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:contract.max_work_units_per_step,step_budget_us:u64::from(contract.max_step_micros)};
                let before=cx.retained_progress();
                rejected.admit_pending(config,&mut self.session,cx)?;
                let after=cx.retained_progress();
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}));
            }
            if rejected.terminal_is_empty(){
                let bytes=size_of_val(rejected);
                if grant.maximum_copy_bytes<bytes{return Ok(PluginLifecycleStep::Progress(Default::default()));}
                drop(self.session_rejected.take());self.stage=MountedTypedCommandFullOperationStage::Publishing;
                if !self.user_cancel_requested{self.terminal_fault.get_or_insert_with(||ArtifactBoundedToolFault::from_fault(&Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.admission-capacity"),"typed operation worker session admission was refused by the process-wide session capacity")));}
                if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
            }
            let demand=rejected.retirement_demands(grant.maximum_copy_bytes)?;
            return semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant|{let step=rejected.close_step(cx)?.admit(grant,rejected.terminal_is_empty())?;Ok((match step{
                semio_framework_job::InteractiveJobCloseStep::Pending{progress}|semio_framework_job::InteractiveJobCloseStep::Complete{progress}=>PluginLifecycleStep::Progress(progress),
                semio_framework_job::InteractiveJobCloseStep::Blocked=>PluginLifecycleStep::AwaitingInput{reason:"typed operation rejected-session close awaits its worker handback"},

            },false))}).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        let session=self.session.as_mut().ok_or_else(||Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.typed-operation-session"),"typed operation lost its persistent worker session before publication"))?;
        if self.worker_fault_capture.is_some(){
            let detail=match session.checked_out_outcome(){
                Ok(Some(semio_framework_job::JobOutcomeView::Fault{detail,..}))=>detail,
                _=>return Ok(PluginLifecycleStep::Blocked{reason:"original bounded capture lost its checked-out fault descriptor"}),
            };
            let step=advance_original_fault_capture(&mut self.worker_fault_capture,detail,&mut self.terminal_fault,grant);
            if self.worker_fault_capture.is_none()&&self.terminal_fault.is_some(){self.finish_original_worker_fault_capture();}
            return Ok(step);
        }
        if self.worker_outcome_pending{
            let before=cx.retained_progress();let reserved=cx.reserved_return_progress();
            if session.acknowledge_checked_out_outcome(cx)?{self.worker_outcome_pending=false;self.worker_resume_pending=true;}
            let after=semio_plugin_ownership::bounded_ownership::original_lifecycle_net_after(cx.retained_progress(),reserved,cx.reserved_return_progress());
            return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,after)?));
        }
        if self.worker_resume_pending{
            if self.terminal_seen{session.begin_close();}else if session.resume().is_err(){return Ok(PluginLifecycleStep::AwaitingInput{reason:"typed operation outcome handback awaits its original worker session"});}
            self.worker_resume_pending=false;
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
        }
        if self.terminal_seen{
            if session.terminal_is_empty(){
                drop(self.session.take());self.stage=if self.verb==semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID && self.terminal_fault.is_none() { MountedTypedCommandFullOperationStage::Retiring } else { MountedTypedCommandFullOperationStage::Publishing };
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
            }
            if self.terminal_fault.is_some(){
                self.stage=MountedTypedCommandFullOperationStage::Publishing;
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
            }
            if let Some(step)=return_session_cancel_alias(session,&self.cancellation_lease,cx,grant){return step.map_err(semio_framework_job::OriginalTurnFailure::from);}
            let demand=match session.retirement_demands(grant.maximum_copy_bytes){
                Ok(demand)=>demand,
                Err(semio_framework_job_worker::WorkerJobDemandError::Contention(_))=>return Ok(PluginLifecycleStep::AwaitingInput{reason:"typed operation original worker close quote awaits its handback"}),
                Err(semio_framework_job_worker::WorkerJobDemandError::Refused(error))=>return Err(error.into())
            };
            return semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant|{let step=session.close_step(cx)?;Ok((match step{
                semio_framework_job_worker_authority::WorkerJobCloseStep::Pending{progress}if progress.fits(grant)=>PluginLifecycleStep::Progress(progress),
                semio_framework_job_worker_authority::WorkerJobCloseStep::Complete{progress}if progress.fits(grant)&&session.terminal_is_empty()=>PluginLifecycleStep::Progress(progress),
                semio_framework_job_worker_authority::WorkerJobCloseStep::Blocked=>PluginLifecycleStep::AwaitingInput{reason:"typed operation mounted session close awaits its worker handback"},

                _=>return Err(plugin_sdk_fault("typed operation worker violated its original grant or terminal witness").with_retained_progress(step.progress()).into())
            },false))}).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if self.worker_semantic_pending{
            if self.verb == semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID && (self.user_cancel_requested || cx.is_cancelled()) && session.checked_out_outcome_descriptor().is_some() {
                let bytes = 3 * size_of::<bool>();
                if grant.maximum_copy_bytes < bytes || cx.fuel_remaining() == 0 { return Ok(PluginLifecycleStep::Progress(Default::default())); }
                self.terminal_seen = true; self.worker_semantic_pending = false; self.worker_outcome_pending = true;
                if let Some(lease) = self.cancellation_lease.as_ref() { lease.cancel(); }
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
            }
            let outcome=match session.checked_out_outcome(){
                Ok(Some(original))=>original,
                Ok(None)=>{
                    if let Some(view)=session.checked_out_continuation(){
                        let failure=view.callback.or(view.qualification).or(view.receipt_qualification);
                        let authored=failure.and_then(|failure|match &failure.primary{semio_framework_job::OriginalTurnPrimary::Fault(fault)=>Some(ArtifactBoundedToolFault::from_fault(fault)),semio_framework_job::OriginalTurnPrimary::Domain(original)=>Some(ArtifactBoundedToolFault::from_fault(&Fault::new(FaultOrigin::App,FaultCode::new(original.code()),original.message()))),_=>None});
                        self.terminal_fault.get_or_insert_with(||authored.unwrap_or_else(||ArtifactBoundedToolFault::from_fault(&worker_continuation_fault(failure))));
                        self.terminal_seen=true;
                        if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}
                    }
                    self.worker_semantic_pending=false;self.worker_resume_pending=true;return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
                },
                Err(error) if self.verb == semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID => return Err(error.into()),
                Err(_)=>return Ok(PluginLifecycleStep::Blocked{reason:"typed operation original checked-out descriptor cannot be borrowed"}),
            };
            if let semio_framework_job::JobOutcomeView::Fault{detail,..}=&outcome{
                let step=advance_original_fault_capture(&mut self.worker_fault_capture,detail,&mut self.terminal_fault,grant);
                if self.worker_fault_capture.is_none()&&self.terminal_fault.is_some(){self.finish_original_worker_fault_capture();}
                return Ok(step);
            }
            if self.verb == semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID && !self.user_cancel_requested && !cx.is_cancelled() && matches!(&outcome, semio_framework_job::JobOutcomeView::Complete { output: Some(_), .. }) {
                return Ok(PluginLifecycleStep::AwaitingInput { reason: "projection result awaits its exact mounted recipient" });
            }
            self.terminal_seen=outcome.is_terminal();
            match outcome{
                semio_framework_job::JobOutcomeView::CheckpointReady{applied_progress,..}=>{let next=self.progress.unwrap_or(0).max(applied_progress);self.progress_pending|=self.progress!=Some(next);self.progress=Some(next);},
                semio_framework_job::JobOutcomeView::Cancelled{..}=>if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();},
                _=>{}
            }
            if self.terminal_seen&&(self.progress.is_some()||self.contract.is_some_and(|contract|matches!(contract.shape,semio_framework::ToolExecutionShape::Resumable))){self.progress_pending=true;}
            self.worker_semantic_pending=false;self.worker_outcome_pending=true;
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
        }
        let step_fuel=cx.fuel_remaining().min(contract.max_work_units_per_step);
        let step_deadline_us=cx.now_us().map_or(cx.deadline_us(),|now|now.saturating_add(u64::from(contract.max_step_micros)));
        let producer=RetainedCloneGrant{maximum_items:cx.retained_grant().maximum_items,..grant};
        let diagnostic_fuel = semio_framework_trace::runtime_diagnostics_enabled().then(|| cx.fuel_remaining());
        let pumped = cx.with_retained_loan(producer,|loaned|loaned.with_original_work_loan(step_fuel,step_deadline_us,|same|session.pump_one_for_interactive_turn(same)));
        if let Some(before) = diagnostic_fuel {
            LAST_WORKER_STEP.with(|slot| slot.set(Some((
                self.meta.instance_id,
                self.operation.operation.0,
                cx.stage(),
                pumped.as_ref().ok().copied(),
                before.saturating_sub(cx.fuel_remaining()),
                session.checked_out_retained_step_progress(),
                session.checked_out_outcome_descriptor().is_some(),
                session.last_step_end_us(),
            ))));
        }
        match pumped {
            Ok(semio_framework_job_worker::WorkerJobPoll::Outcome|semio_framework_job_worker::WorkerJobPoll::Terminal)=>{
                let Some((issued,progress))=session.take_checked_out_retained_step_receipt()else{return Ok(PluginLifecycleStep::Blocked{reason:"typed operation original worker receipt awaits its sole recipient"});};
                self.worker_semantic_pending=true;
                if !progress.fits(issued)||!progress.fits(producer)||issued.maximum_items>producer.maximum_items||issued.maximum_copy_bytes>producer.maximum_copy_bytes||issued.maximum_capacity_bytes>producer.maximum_capacity_bytes||issued.maximum_release_bytes>producer.maximum_release_bytes||issued.maximum_depth>producer.maximum_depth{return Err(plugin_sdk_fault("typed operation original worker receipt exceeded its received turn").with_retained_progress(progress).into());}
                if matches!(session.checked_out_outcome(),Ok(None))&&session.resume().is_ok(){self.worker_semantic_pending=false;}
                Ok(PluginLifecycleStep::Progress(progress))
            }
            Ok(semio_framework_job_worker::WorkerJobPoll::Submitted|semio_framework_job_worker::WorkerJobPoll::Rejected)=>Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),
            Ok(_)=>{cx.note_silent_gate("worker:awaits-next-outcome",None);Ok(PluginLifecycleStep::AwaitingInput{reason:"typed operation mounted worker awaits its next outcome"})},
            Err(failure)=>Err(failure)

        }
    
            })()?;Ok((step,self.terminal_is_empty()))
        }).map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    /// 🔔️ Exposes the captured canonical wire only after every original fault byte has been funded.
    fn finish_original_worker_fault_capture(&mut self) {
        self.terminal_seen=true;self.worker_semantic_pending=false;self.worker_outcome_pending=true;
        if (self.progress.is_some()||self.contract.is_some_and(|contract|matches!(contract.shape,semio_framework::ToolExecutionShape::Resumable))){self.progress_pending=true;}
        if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}
    }

    pub fn next_token(&self) -> TypedOperationResultToken {
        TypedOperationResultToken { receiver: self.meta.instance_id, operation: self.operation.operation.0, generation: self.operation.generation.0, sequence: self.result_sequence, attempt: 1 }
    }

    pub fn queue_page(&mut self, page: TypedOperationResultPage) -> Result<(), Fault> {
        if self.stage != MountedTypedCommandFullOperationStage::Publishing || self.result_page.is_some() || self.page_publication_pending() {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.result-page-state"), "typed operation can retain exactly one unacknowledged result page"));
        }
        self.result_page = Some(page);
        self.result_page_presented = false;
        self.stage = MountedTypedCommandFullOperationStage::AwaitingAck;
        Ok(())
    }

    pub fn reject_cancelled_publication(&mut self)->Result<bool,Fault>{if self.stage!=MountedTypedCommandFullOperationStage::Publishing||self.page_publication_pending(){return Ok(false)}let lease=self.cancellation_lease.as_ref().ok_or_else(||plugin_sdk_fault("typed-operation publication lacks its exact cancellation lease"))?;Ok(lease.publication_is_cancelled())}

    pub fn result_page_presentation_demands(&self)->Result<RetirementDemand,ValueError>{self.result_page.as_ref().map_or(Ok(Default::default()),|page|{let mut d=page.presentation_demand()?;d.copy_bytes+=size_of::<bool>();Ok(d)})}
    pub fn take_result_page(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(Option<TypedOperationResultPage>,RetainedCloneProgress),Fault> {
        let grant=effect.grant();
        if self.result_page_presented { return Ok((None,Default::default())); }
        let demand=self.result_page_presentation_demands().map_err(plugin_retirement_fault)?;
        if !plugin_turn_admitted(demand,grant)?{return Ok((None,Default::default()));}
        let Some(page)=self.result_page.as_mut()else{return Ok((None,Default::default()))};
        let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<bool>(),..grant};
        let(result,mut progress)=page.present(&mut effect.nested(child)).map_err(plugin_retirement_fault)?;
        if result.is_some(){self.result_page_presented=true;progress.copied_bytes+=size_of::<bool>();}
        Ok((result,progress))
    }

    /// 📬️ Retires the acknowledged producer page under its unchanged original caller before another publication.
    pub fn advance_acknowledged_result_page(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        if !self.source_identity.matches(cx) {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "result page retirement requires its original source caller").into());
        }
        self.validate_original_producer_source(cx)?;
        let grant = cx.retained_grant();
        let demand = self.result_page_retirement_demands(grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_source_effect_step(cx, grant, demand, |_, effect| {
            let progress = self.result_page_retirement_step(effect)?;
            let complete = !self.result_page_retirement_pending();
            Ok((if complete { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) }, complete))
        }).map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    /// ♻️ Spends ONE bounded retirement turn on the pending store publication its owner already closed (acknowledged result, refused preparation or cancelled authority): the publication unit would otherwise wait for a maintenance turn that no host guarantees, so a closing owner stalled the operation until the publication-stall ceiling faulted it. The turn reports its own progress and yields to cancellation like every retirement step.
    pub fn advance_closing_publication(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let demand = self.granted_retirement_demands(grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx, grant, demand, |same, actual| {
            let step = self.granted_retirement_step(same, actual)?;
            Ok((PluginLifecycleStep::Progress(step.progress()), false))
        }).map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    pub fn result_page_retirement_pending(&self)->bool{self.result_page.is_some()&&self.stage!=MountedTypedCommandFullOperationStage::AwaitingAck}
    pub(crate) fn result_page_retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.result_page.as_ref().map_or(Ok(Default::default()),|page|{let mut d=page.next_close_demand(body.saturating_sub(size_of::<Option<TypedOperationResultPage>>()+size_of::<bool>()))?;d.copy_bytes+=size_of::<Option<TypedOperationResultPage>>()+size_of::<bool>();Ok(d)})}
    pub(crate) fn result_page_retirement_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,Fault>{
        let grant=effect.grant();
        if !self.result_page_retirement_pending(){return Ok(Default::default());}
        let demand=self.result_page_retirement_demands(grant.maximum_copy_bytes).map_err(plugin_retirement_fault)?;if !plugin_turn_admitted(demand,grant)?{return Ok(Default::default());}let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<Option<TypedOperationResultPage>>()-size_of::<bool>(),..grant};let page=self.result_page.as_mut().unwrap();if page.lane==TypedOperationResultLane::Fault{self.terminal_fault.get_or_insert_with(||ArtifactBoundedToolFault::from_fault(&semio_plugin_decl_tool_records::decode_typed_operation_fault_page(page.bytes())));}let mut progress=page.close_step(&mut effect.nested(child)).map_err(plugin_retirement_fault)?.progress();
        if page.terminal_is_empty(){self.result_page=None;self.result_page_presented=false;progress.copied_bytes+=size_of::<Option<TypedOperationResultPage>>()+size_of::<bool>();}
        Ok(progress)
    }

    /// 🏁️ The terminal publication this operation currently presents to its owner: a captured fault, a fault page, a cancelled terminal page, or a successful terminal or download page; `None` while only progress pages are presented. See [`Self::acknowledge_result_page`].
    pub fn terminal_publication(&self) -> Option<Result<(), ArtifactBoundedToolFault>> {
        use semio_plugin_decl_tool_records::decode_typed_operation_fault_page;
        self.terminal_fault.map(Err).or_else(|| {
            let page = self.result_page.as_ref()?;
            match page.lane {
                TypedOperationResultLane::Fault => Some(Err(ArtifactBoundedToolFault::from_fault(&decode_typed_operation_fault_page(page.bytes())))),
                TypedOperationResultLane::Terminal if self.user_cancel_requested => Some(Err(ArtifactBoundedToolFault::from_fault(&Fault::from("original media import was cancelled")))),
                TypedOperationResultLane::Terminal | TypedOperationResultLane::Download => Some(Ok(())),
                _ => None,
            }
        })
    }

    fn original_read_should_park(worker: bool, waiting: bool, cancelled: bool, settled: bool) -> bool { worker && waiting && !cancelled && settled }
    /// ⏸️ Parks only the settled worker of the operation whose Original reply is outstanding.
    pub fn original_read_parked(&self) -> bool {
        Self::original_read_should_park(
            self.stage == MountedTypedCommandFullOperationStage::Worker,
            self.original_read_wake.as_ref().is_some_and(|wake| wake.is_waiting()),
            self.user_cancel_requested || self.terminal_seen || self.cancellation_lease.as_ref().is_some_and(|lease| lease.cancel_token().is_cancelled_now()),
            !self.original_producer_pending() && self.session_rejected.is_none() && !self.worker_semantic_pending && !self.worker_outcome_pending && !self.worker_resume_pending && self.worker_fault_capture.is_none() && self.session.as_ref().is_some_and(|session| session.poll() == semio_framework_job_worker::WorkerJobPoll::Idle),
        )
    }

    pub fn acknowledge_result_page(&mut self, token: TypedOperationResultToken) -> Result<bool, Fault> {
        if self.result_page.as_ref().is_some_and(|page| page.token == token && (page.lane == TypedOperationResultLane::WindowSelection || (page.lane == TypedOperationResultLane::CommitWitness && self.page_publication.unavailable_witness != Some(token)))) { return Ok(false) }
        self.acknowledge_result_page_inner(token)
    }

    /// ✅️ Applies one exact page acknowledgement whose authority the caller already proved: a plain ACK for every lane except a committed witness page, which only its settled delivery receipt may acknowledge.
    pub(crate) fn acknowledge_result_page_inner(&mut self, token: TypedOperationResultToken) -> Result<bool, Fault> {
        let Some(page) = self.result_page.as_ref() else { return Ok(false) };
        if page.token != token || self.stage != MountedTypedCommandFullOperationStage::AwaitingAck {
            return Ok(false);
        }
        let lane = page.lane;
        if matches!(
            lane,
            TypedOperationResultLane::Artifact
                | TypedOperationResultLane::Config
                | TypedOperationResultLane::Draft
                | TypedOperationResultLane::Presence
                | TypedOperationResultLane::Transient
                | TypedOperationResultLane::WindowConfig
                | TypedOperationResultLane::WindowTransient
        ) && !self.pending_artifact_publication.as_mut().is_some_and(PendingArtifactStorePublication::acknowledge)
        {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.artifact-publication-ack"), "artifact-store result ACK lost its exact pending publication authority"));
        }
        if lane == TypedOperationResultLane::Child && !self.owned_child_committed && !self.pending_child_publication.as_mut().is_some_and(PendingChildGroupPublication::acknowledge) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.child-publication-ack"), "child-group result ACK lost its exact committed publication authority"));
        }
        if lane == TypedOperationResultLane::Diagnostic && !self.diagnostics.as_mut().is_some_and(|owner|owner.acknowledge(token)) {
            return Err(plugin_sdk_fault("diagnostic result ACK lost its exact original source authority"));
        }
        if lane == TypedOperationResultLane::Child && self.owned_child_committed { self.owned_child_result_pending = false; }
        if matches!(lane, TypedOperationResultLane::Terminal | TypedOperationResultLane::Download) && !self.user_cancel_requested && self.terminal_fault.is_none() && !self.cancellation_lease.as_ref().is_some_and(ToolCancellationLease::publication_is_cancelled) {
            operation_published(self.meta.instance_id, self.operation.operation.0);
        }
        self.result_sequence = self.result_sequence.checked_add(1).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.result-sequence"), "typed-operation result sequence exhausted"))?;
        self.stage = if matches!(lane, TypedOperationResultLane::Terminal | TypedOperationResultLane::Fault | TypedOperationResultLane::Download) {
            MountedTypedCommandFullOperationStage::Retiring
        } else {
            MountedTypedCommandFullOperationStage::Publishing
        };
        if lane == TypedOperationResultLane::CommitWitness && self.page_publication.unavailable_witness == Some(token) {
            self.page_publication.unavailable_witness = None;
            self.page_publication.witness_requested = false;
            self.page_publication.plan = self.page_publication.deferred_terminal.take();
        }
        if self.stage==MountedTypedCommandFullOperationStage::Retiring{if let Some(owner)=self.diagnostics.as_mut(){owner.begin_close();}}
        Ok(true)
    }

    /// 🎟️ Reports the physical quote and phases of a live worker session admission.
    pub fn session_admission_wait(&self) -> Result<Option<(RetirementDemand, (&'static str, &'static str))>, ValueError> {
        if self.stage != MountedTypedCommandFullOperationStage::Worker || self.user_cancel_requested || self.terminal_seen { return Ok(None); }
        let Some(source) = self.session_rejected.as_ref().filter(|source| source.admission_pending()) else { return Ok(None) };
        Ok(Some((source.admission_demands()?, source.admission_phases())))
    }

    /// 📏️ Quotes the exact next [`Self::drive_worker_step`] turn of a Worker-stage operation.
    pub fn worker_step_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let item = RetirementDemand { depth: 1, ..Default::default() };
        if self.stage != MountedTypedCommandFullOperationStage::Worker { return Ok(Default::default()); }
        if self.original_producer_pending(){return if self.user_cancel_requested||self.terminal_seen{self.original_producer_retirement_demands(body)}else{Ok(item)};}
        if let Some(source)=self.session_rejected.as_ref(){return if source.admission_pending(){source.admission_demands()}else{self.worker_retirement_demands(body)};}
        let Some(session) = self.session.as_ref() else { return Ok(item) };
        if self.worker_fault_capture.is_some() {
            return match session.checked_out_outcome() {
                Ok(Some(semio_framework_job::JobOutcomeView::Fault { detail, .. })) => original_fault_capture_demands(&self.worker_fault_capture, detail),
                _ => Ok(item),
            };
        }
        if self.worker_outcome_pending || (self.terminal_seen && !self.worker_resume_pending) { return self.worker_retirement_demands(body); }
        Ok(item)
    }

    /// 🧭️ Whether the next worker lifecycle step is funded by the Close family: cancellation, terminal work, a refused admission and producer retirement always are, and so is an outcome acknowledgement the `preparation` grant cannot fund. A non-terminal outcome whose acknowledgement fits it stays in the preparation family, so one host turn drives pump, semantic, acknowledgement and resume back to back instead of alternating families (one receipt family per host turn).
    pub fn worker_step_is_closing(&self, cancelled: bool, preparation: RetainedCloneGrant) -> bool {
        if cancelled || self.terminal_seen || self.user_cancel_requested || self.producer_request_retirement.is_some() || self.session_rejected.is_some() { return true; }
        self.worker_outcome_pending && self.worker_step_demands(preparation.maximum_copy_bytes).map_or(true, |demand| !semio_framework_value::retained_clone::retained_clone_grant_admits(preparation, demand))
    }

    fn worker_retirement_pending(&self) -> bool {
        self.original_producer_pending() || self.session.is_some() || self.session_rejected.is_some() || self.worker_semantic_pending || self.worker_outcome_pending || self.worker_fault_capture.is_some()
    }

    /// 📏️ Quotes the exact next [`Self::retire_worker_step`] turn.
    fn worker_retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let item = RetirementDemand { depth: 1, ..Default::default() };
        if self.original_producer_pending(){return self.original_producer_retirement_demands(body);}
        if let Some(rejected) = self.session_rejected.as_ref() {
            if rejected.terminal_is_empty() { return Ok(if self.session.is_some() { item } else { RetirementDemand { copy_bytes: size_of_val(rejected), ..item } }); }
            return rejected.retirement_demands(body);
        }
        if let Some(session) = self.session.as_ref() {
            if session.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: size_of_val(session), ..item }); }
            return match session.retirement_demands(body) {
                Ok(demand) => Ok(demand),
                Err(semio_framework_job_worker::WorkerJobDemandError::Contention(_)) => Ok(item),
                Err(semio_framework_job_worker::WorkerJobDemandError::Refused(error)) => Err(error),
            };
        }
        Ok(item)
    }

    /// ♻️ Closes the original mounted worker session, its refused admission and its inline capture markers under the unchanged grant.
    fn retire_worker_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        self.validate_original_producer_source(cx)?;
        let grant=cx.retained_grant();let demand=self.worker_retirement_demands(grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant|{
            let step=(||->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
        let item = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if self.original_producer_pending(){return self.retire_original_producer(cx,grant);}
        if let Some(rejected) = self.session_rejected.as_mut() {
            if rejected.terminal_is_empty() {
                let bytes = size_of_val(rejected);
                drop(self.session_rejected.take());
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_bytes: bytes, ..item }));
            }
            let demand = rejected.retirement_demands(grant.maximum_copy_bytes)?;
            return semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant| {
                let step = rejected.close_step(cx)?.admit(grant, rejected.terminal_is_empty())?;
                Ok((match step {
                    semio_framework_job::InteractiveJobCloseStep::Pending { progress } | semio_framework_job::InteractiveJobCloseStep::Complete { progress } => PluginLifecycleStep::Progress(progress),
                    semio_framework_job::InteractiveJobCloseStep::Blocked => PluginLifecycleStep::AwaitingInput { reason: "typed operation rejected-session close awaits its worker handback" },

                }, false))
            }).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if let Some(session) = self.session.as_mut() {
            if session.terminal_is_empty() {
                let bytes = size_of_val(session);
                drop(self.session.take());
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_bytes: bytes, ..item }));
            }
            session.begin_close();
            if let Some(step) = return_session_cancel_alias(session, &self.cancellation_lease, cx, grant) { return step.map_err(semio_framework_job::OriginalTurnFailure::from); }
            let demand = match session.retirement_demands(grant.maximum_copy_bytes) {
                Ok(demand) => demand,
                Err(semio_framework_job_worker::WorkerJobDemandError::Contention(_)) => return Ok(PluginLifecycleStep::AwaitingInput { reason: "typed operation original worker close quote awaits its handback" }),
                Err(semio_framework_job_worker::WorkerJobDemandError::Refused(error)) => return Err(error.into()),
            };
            return semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant| {
                let step = session.close_step(cx)?;
                Ok((match step {
                    semio_framework_job_worker_authority::WorkerJobCloseStep::Pending { progress } if progress.fits(grant) => PluginLifecycleStep::Progress(progress),
                    semio_framework_job_worker_authority::WorkerJobCloseStep::Complete { progress } if progress.fits(grant) => PluginLifecycleStep::Progress(progress),
                    semio_framework_job_worker_authority::WorkerJobCloseStep::Blocked => PluginLifecycleStep::AwaitingInput { reason: "typed operation mounted session close awaits its worker handback" },

                    _ => return Err(plugin_sdk_fault("typed operation worker violated its original grant or terminal witness").with_retained_progress(step.progress()).into()),
                }, false))
            }).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        self.worker_fault_capture = None;
        self.worker_semantic_pending = false;
        self.worker_outcome_pending = false;
        Ok(PluginLifecycleStep::Progress(item))
    
            })()?;Ok((step,self.terminal_is_empty()))
        }).map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    /// 📏️ Quotes the exact next [`Self::retirement_step`] turn, one original owner at a time in the same order.
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let item = RetirementDemand { depth: 1, ..Default::default() };
        if self.result_page_retirement_pending(){return self.result_page_retirement_demands(body);}
        if !self.page_publication.terminal_is_empty(){return self.page_publication.close_demands(body);}
        if let Some(owner)=self.committed_witness.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>>>(),release_bytes:size_of::<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>(),..item})}else{owner.retirement_demands()}}
        if self.close_fault_pending() { return self.close_fault_demands(body); }
        if self.worker_retirement_pending() { return self.worker_retirement_demands(body); }
        if self.original_read_wake.is_some() || self.original_read_wake_retirement.is_some() { return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.original_read_wake,&self.original_read_wake_retirement,body); }
        if let Some(owner)=self.diagnostics.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<diagnostic_publication::OperationDiagnosticPublication>>(),..item})}else{owner.next_demand(body)}}
        if self.pending_window_config_receipt.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<store::os_store::presence::LaneItemReceipt>(), ..item }); }
        if self.granted_retirement_ready() && self.granted_retirement_pending() { return self.granted_retirement_demands(body); }
        if self.publication_retirement.is_none() {
            if self.meta.view_state.is_some() { return store::os_store::snapshot_read::artifact_retirement_shared_lease_birth_demands(&self.meta.view_state); }
            if self.window_config_authority.is_some() { return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.window_config_authority); }
            if self.window_transient_authority.is_some() { return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.window_transient_authority); }
        }
        if self.captured_child_content.is_some() { return Ok(RetirementDemand{capacity_bytes:semio_framework_value::retirement::arc_custody::shared_retirement_birth_bytes::<ChildContentView>(),..item}); }
        if self.pending_publication_outcome.pending() || self.pending_publication_outcome.report.is_some() { return Ok(RetirementDemand { copy_bytes: self.pending_publication_outcome.copy_demand(), ..item }); }
        if self.verb.capacity() != 0 { return Ok(RetirementDemand { release_bytes: self.verb.capacity(), ..item }); }
        if self.meta.actor.has_owner() { return Ok(RetirementDemand { release_bytes: self.meta.actor.original_allocation_bytes(), ..item }); }
        if let Some(caller)=self.original_emission_caller.as_ref(){return if caller.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_framework_job::OriginalCallerSourceLoan>>()+size_of::<Option<(u64,u64)>>()+size_of::<Option<usize>>(),..item})}else{Ok(caller.retirement_demands())}}
        Ok(Default::default())
    }

    /// 🎟️ Returns each original mounted owner under the caller's unchanged grant.
    pub fn retirement_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        self.validate_original_producer_source(cx)?;
        let grant=cx.retained_grant();let demand=self.retirement_demands(grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant|{
            let step=(||->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
        let empty = RetainedCloneProgress::default();
        let item = RetainedCloneProgress { copied_items: 1, ..empty };
        if self.stage != MountedTypedCommandFullOperationStage::Retiring { return Ok(PluginLifecycleStep::Blocked { reason: "typed operation is not admitted for retirement" }); }
        if self.result_page_retirement_pending(){let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|self.result_page_retirement_step(effect))?else{return Ok(PluginLifecycleStep::Progress(Default::default()))};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));return result.map(PluginLifecycleStep::Progress).map_err(Into::into);}
        if !self.page_publication.terminal_is_empty(){let Some((poll,_))=cx.with_original_effect(grant,|_,effect|self.page_publication.close_step(effect))?else{return Ok(PluginLifecycleStep::Progress(Default::default()))};let turn=semio_plugin_ownership::bounded_ownership::plugin_poll_outcome(poll);cx.consume_work(turn.work);return turn.result.map(|step|PluginLifecycleStep::Progress(step.progress())).map_err(Into::into);}
        if self.result_page.is_some() { return Ok(PluginLifecycleStep::Blocked { reason: "typed operation retains an unacknowledged result page" }); }
        if self.terminal_is_empty() { return Ok(PluginLifecycleStep::Complete(empty)); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if !plugin_grant_funds(demand, grant) { return Ok(PluginLifecycleStep::Progress(empty)); }
        if let Some(owner)=self.committed_witness.as_mut(){
            if !owner.terminal_is_empty(){return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|Ok((PluginLifecycleStep::Progress(owner.close_step(effect)?.progress()),false))).map_err(semio_framework_job::OriginalTurnFailure::from);}
            drop(self.committed_witness.take());
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_bytes:size_of::<Option<Box<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>>>(),released_bytes:size_of::<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>(),..item}));
        }
        if self.close_fault_pending(){return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|Ok((PluginLifecycleStep::Progress(self.close_fault_step(effect)?.progress()),false))).map_err(semio_framework_job::OriginalTurnFailure::from);}
        if self.worker_retirement_pending() { return self.retire_worker_step(cx); }
        if self.original_read_wake.is_some() || self.original_read_wake_retirement.is_some() { return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|{let step=semio_plugin_ownership::bounded_ownership::plugin_settle_value(semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.original_read_wake,&mut self.original_read_wake_retirement,effect))?;Ok((PluginLifecycleStep::Progress(step.progress()),false))}).map_err(semio_framework_job::OriginalTurnFailure::from); }
        if self.pending_window_config_receipt.take().is_some(){return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_bytes:size_of::<store::os_store::presence::LaneItemReceipt>(),..item}));}
        if self.granted_retirement_ready() && self.granted_retirement_pending() {
            let step = self.granted_retirement_step(cx,grant)?;
            semio_framework_value::retained_clone::admit_retained_clone_progress(grant, step.progress(), "typed operation granted retirement")?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.publication_retirement.is_none()&&(self.meta.view_state.is_some()||self.window_config_authority.is_some()||self.window_transient_authority.is_some()) {
            if let Some((demand, work)) = view_retirement::compact_demands(&self.meta.view_state).filter(|(demand, work)| {
                plugin_grant_funds(*demand, grant) && cx.fuel_remaining() >= *work
            }) {
                return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect| {
                    let progress = view_retirement::compact_close(&mut self.meta.view_state, demand, work, effect)?;
                    Ok((PluginLifecycleStep::Progress(progress),false))
                }).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|{
                let step=if self.meta.view_state.is_some(){store::os_store::snapshot_read::artifact_retirement_admit_shared_lease(&mut self.meta.view_state,&mut self.publication_retirement,effect)}
                    else if self.window_config_authority.is_some(){store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.window_config_authority,&mut self.publication_retirement,effect)}
                    else{store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.window_transient_authority,&mut self.publication_retirement,effect)};
                Ok((PluginLifecycleStep::Progress(step.result?.progress()),false))
            }).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if self.captured_child_content.is_some(){return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|{let(original,retirement)=(&mut self.captured_child_content,&mut self.publication_retirement);let step=semio_plugin_ownership::bounded_ownership::plugin_settle_value(semio_plugin_job_receiving::original_steps::replied::<semio_framework_value::OriginalRetirementFailure>(effect,|effect,reply|semio_framework_value::retirement::arc_custody::admit_shared_retirement_into(original,retirement,effect,reply).map(drop)))?;Ok((PluginLifecycleStep::Progress(step.progress()),false))}).map_err(semio_framework_job::OriginalTurnFailure::from);}
        if self.pending_publication_outcome.pending() || self.pending_publication_outcome.report.is_some() {
            let bytes = self.pending_publication_outcome.copy_demand();
            self.pending_publication_outcome = PendingPublicationOutcome::new();
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_bytes: bytes, ..item }));
        }
        if self.verb.capacity() != 0 { let original = std::mem::take(&mut self.verb); let bytes = original.capacity(); drop(original); return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { released_bytes: bytes, ..item })); }
        if self.meta.actor.has_owner() {
            let original = std::mem::take(&mut self.meta.actor);
            return match original.close_original_lease(grant) {
                Ok((text, progress)) => { let released = text.as_ref().map_or(0, String::capacity); drop(text); Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { released_bytes: progress.released_bytes + released, ..progress })) }
                Err((error, original)) => { self.meta.actor = original; Err(error.into()) }
            };
        }
        if let Some(caller)=self.original_emission_caller.as_mut(){
            if caller.terminal_is_empty(){self.original_emission_caller.take();self.original_emission_decoder=None;self.original_emission_body=None;return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_bytes:demand.copy_bytes,..item}))}
            let step=caller.close_step(cx.original_source_parent()?,cx)?;return Ok(PluginLifecycleStep::Progress(step.progress()))
        }
        if !self.terminal_is_empty() { return Ok(PluginLifecycleStep::Blocked { reason: "original mounted authority awaits its typed retirement issuer" }); }
        Ok(PluginLifecycleStep::Complete(empty))
    
            })()?;Ok((step,self.terminal_is_empty()))
        }).map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    /// 📏️ Quotes cancellation handback separately from original owner retirement.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.stage == MountedTypedCommandFullOperationStage::Retiring { self.retirement_demands(body) }
        else { Ok(RetirementDemand { depth: 1, ..Default::default() }) }
    }

    /// 🎟️ Withdraws inline result custody before closing retained originals.
    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        let grant=cx.retained_grant();let demand=self.close_demands(grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|cx,grant|{
            let step=(||->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
        let demand = self.close_demands(grant.maximum_copy_bytes)?;
        if !plugin_grant_funds(demand, grant) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        if self.stage == MountedTypedCommandFullOperationStage::Retiring { return self.retirement_step(cx); }
        self.user_cancel_requested = true;
        if let Some(owner)=self.diagnostics.as_mut(){owner.begin_close();}
        self.ui_pending = false;
        self.progress_pending = false;
        self.stage = MountedTypedCommandFullOperationStage::Retiring;
        Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    
            })()?;Ok((step,self.terminal_is_empty()))
        }).map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.stage == MountedTypedCommandFullOperationStage::Retiring
            && self.session.is_none()
            && self.original_emission_caller.is_none() && self.original_emission_decoder.is_none() && self.original_emission_body.is_none()
            && self.producer_request.is_none()
            && self.producer_request_retirement.is_none()
            && self.session_rejected.is_none()
            && !self.worker_semantic_pending
            && !self.worker_outcome_pending
            && self.worker_fault_capture.is_none()
            && self.publication.is_none()
            && self.pending_artifact_publication.is_none()
            && self.publication_recovery_scope.is_none()
            && self.publication_failure.terminal_is_empty()
            && self.pending_stream_abort.is_none()
            && self.stream_abort_resident.terminal_is_empty()
            && !self.pending_publication_outcome.pending() && self.pending_publication_outcome.report.is_none()
            && self.pending_child_publication.is_none()
            && self.owned_child_group.is_none()
            && self.captured_child_content.is_none()
            && self.committed_witness.is_none()
            && self.result_page.is_none()&&self.page_publication.terminal_is_empty()&&!self.page_publication.witness_abandon_receipt_pending
            && self.diagnostics.is_none()
            && self.raw_input.is_none()
            && self.output_chunks.is_none()
            && self.reserved_producer.is_none()
            && self.completion.is_none()
            && self.completion_retirement.is_none()
            && self.publication_retirement.is_none()
            && self.output_retirement.is_none()
            && self.cancellation_lease.is_none() && self.cancellation_retirement.is_none() && self.pending_window_config_receipt.is_none()
            && self.actor_capture.is_none()&&self.actor_capture_pending.terminal_is_empty()
            && self.verb.capacity() == 0
            && !self.meta.actor.has_owner()
            && self.meta.view_state.is_none()
            && self.window_config_authority.is_none()
            && self.window_transient_authority.is_none()
            && self.retained_close_fault.is_none()
            && self.retained_close_fault_retirement.is_none()
            && self.retained_close_fault_refusal.is_none()
    }
}

#[doc(hidden)]
pub fn bounded_json_items(value: Option<&DslValue>, maximum: usize) -> Result<usize, Fault> {
    let mut count = 1usize;
    let mut pending = value.into_iter().collect::<Vec<_>>();
    while let Some(value) = pending.pop() {
        count = count.checked_add(1).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.decoded-limit"), "decoded item count overflowed"))?;
        if count > maximum {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.decoded-limit"), format!("decoded command contains {count} items; maximum is {maximum}")));
        }
        match value {
            DslValue::Array(values) => pending.extend(values),
            DslValue::Object(values) => {
                count = count.checked_add(values.len()).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.decoded-limit"), "decoded item count overflowed"))?;
                if count > maximum {
                    return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.decoded-limit"), format!("decoded command contains {count} items; maximum is {maximum}")));
                }
                pending.extend(values.iter().map(|(_, value)| value));
            }
            _ => {}
        }
    }
    Ok(count)
}


























pub use semio_plugin_job::lifted_full_operation_job::*;

include!("🏭️producer/🦀️.rs");

#[path="📥️emission/🦀️.rs"]
pub mod original_emission;

/// 🩺️ Captures the selected operation's publication stage, ownership flags and store progress.
pub fn publication_witness<A: ArtifactApp>(operation: &MountedTypedCommandFullOperation<A>) -> (MountedTypedCommandFullOperationStage, u8, u64) {
    let flags = u8::from(operation.session.is_some())
        | u8::from(operation.session_rejected.is_some()) << 1
        | u8::from(operation.completion.is_some()) << 2
        | u8::from(operation.publication.is_some()) << 3
        | u8::from(operation.pending_artifact_publication.is_some()) << 4
        | u8::from(operation.worker_outcome_pending) << 5
        | u8::from(operation.terminal_seen) << 6
        | u8::from(operation.result_page.is_some()) << 7;
    (operation.stage, flags, operation.publication_progress)
}

/// 🔢️ Counts consecutive attempts against one owner while its publishing frontier is unchanged.
pub fn observe_publication_stall(streak: &mut u64, attempted: bool, changed: bool, publishing: bool, genesis: bool) -> u64 {
    if !attempted { return 0 }
    if changed || !publishing || genesis {
        *streak = 0;
    } else {
        *streak = streak.saturating_add(1);
    }
    *streak
}


#[cfg(test)]
#[path="🧪️incarnation-gate/🦀️.rs"]
mod incarnation_gate_tests;
