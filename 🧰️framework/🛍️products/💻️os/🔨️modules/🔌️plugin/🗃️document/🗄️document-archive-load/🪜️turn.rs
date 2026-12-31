//! 🪜️ Original archive caller and owner-catalog admission.
use crate::{protocol, store};
use semio_framework::{Fault, FaultFrom};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_decl_app::{ArtifactApp, DOCUMENT_LOAD_FAILED_CODE, document_load_fault};
use semio_plugin_ownership::bounded_ownership::plugin_retirement_fault;
use store::os_store::store_schema::ArtifactEnvelope;

/// 🚦️ The actual caller turn answers the parent history decoder's yield and cancellation checkpoints.
pub struct StepTurn<'a,'b>{pub actual:std::sync::Mutex<&'a mut semio_framework_job::StepContext<'b>>,pub closing:bool}

impl protocol::RetainedHistoryTurn for StepTurn<'_, '_> {
    fn should_yield(&self)->bool{self.actual.try_lock().map_or(true,|cx|if self.closing{cx.retirement_should_yield()}else{cx.should_yield()})}
    fn is_cancelled(&self)->bool{self.actual.try_lock().map_or(true,|cx|cx.is_cancelled())}
}
impl crate::ArchiveWorkTurn for StepTurn<'_,'_>{
    fn work_turn(&self)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>{self.actual.try_lock().ok().and_then(|cx|cx.original_source_turn_identity())}
    fn admits(&self,observed:u64,additional:u64)->Result<bool,ValueError>{
        let cx=self.actual.try_lock().map_err(|_|ValueError::invariant("original archive caller is already borrowed"))?;
        let paused=if self.closing{cx.retirement_should_yield()}else{cx.should_yield()};
        Ok(!paused&&(self.closing||!cx.is_cancelled())&&observed.checked_add(additional).is_some_and(|work|work<=cx.fuel_remaining()))
    }
}

/// 🧾️ Retains a producer's original failure beside any independent caller receiving refusal.
pub fn archive_retirement_failure(error:semio_framework_value::OriginalRetirementFailure,receiving:Option<semio_framework_job::OriginalTurnFailure>,progress:RetainedCloneProgress)->semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure{
 use semio_plugin_ownership::bounded_ownership::{PluginLifecycleFailure,PluginLifecyclePrimary};
 let primary=match receiving{
  None=>PluginLifecyclePrimary::Retirement(error),
  Some(receiving)=>{
   let semio_framework_job::OriginalTurnFailure{effects,primary,receipt_refusal,context_refusal,work_refusal}=receiving;
   let semio_framework_job::OriginalTurnPrimary::Value(receiving_primary)=primary else{unreachable!("native work reconciliation authors value refusals")};
   PluginLifecyclePrimary::RetirementReceiving(semio_framework_job::OriginalRetirementReceivingPrimary{retirement:error,receiving_primary,receiving_effects:effects,receiving_receipt_refusal:receipt_refusal,receiving_context_refusal:context_refusal,receiving_work_refusal:work_refusal})
  }
 };
 PluginLifecycleFailure{effects:progress,primary,receipt_refusal:None,context_refusal:None,work_refusal:None}
}
/// 🧾️ Accepts only an isolated semantic Pack refusal as an optional-head fallback.
pub fn optional_head_decode_refusal(failure: &semio_framework_job::OriginalTurnFailure) -> bool {
    use semio_framework_job::OriginalTurnPrimary;
    use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
    if failure.receipt_refusal.is_some() || failure.context_refusal.is_some() || failure.work_refusal.is_some() { return false; }
    let OriginalTurnPrimary::NativeDecoder(NativeReceivingFailure::Primary(primary)) = &failure.primary else { return false; };
    primary.primary.as_ref().is_some_and(|error| error.kind == semio_framework_value::ValueRefusalKind::InvalidValue)
        && primary.quote_refusal.is_none() && primary.allocation_refusal.is_none() && primary.work_refusal.is_none()
        && primary.work_overrun.is_none() && primary.retirement_failure.is_none() && primary.allocation_failure.is_none()
        && primary.native_allocation.is_none() && primary.receipt_refusal.is_none()
}

pub fn store_owners_are_funded<A: ArtifactApp>(grant: RetainedCloneGrant) -> Result<bool, ValueError> {
    Ok(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, A::document_store_owners_source_demands()?))
}

/// 🧯️ Turns a refused owner-catalog admission into its fault, keeping the receipt the refused build actually spent.
pub fn owners_admission_fault<P, Mutation>(refusal: store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<P, Mutation>) -> Fault
where
    P: store::StoreState,
    Mutation: store::StoreMutationFor<P>,
{
    let store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError { error, owners, progress } = refusal;
    std::mem::forget(owners);
    plugin_retirement_fault(error).with_retained_progress(progress)
}

/// 🧺️ Builds the app's exact owner catalog and hands a rejected envelope to its original retirement; the answer carries both receipts.
pub fn retire_document_archive_envelope<A: ArtifactApp>(envelope: ArtifactEnvelope<A::Snapshot, A::Mutation>, grant: RetainedCloneGrant) -> Result<(Box<dyn store::ErasedSnapshotRetirement>, RetainedCloneProgress), Fault> {
    let (owners, built) = match A::build_document_store_owners(grant) {
        Some(Ok(built)) => built,
        Some(Err(refusal)) => {
            std::mem::forget(envelope);
            return Err(owners_admission_fault(refusal));
        }
        None => {
            std::mem::forget(envelope);
            return Err(document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive hydration lost its exact owner catalog while retiring a rejected envelope"));
        }
    };
    let remaining = RetainedCloneGrant {
        maximum_items: grant.maximum_items.saturating_sub(built.copied_items),
        maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(built.copied_bytes),
        maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(built.retained_capacity_bytes),
        maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(built.released_bytes),
        maximum_depth: grant.maximum_depth,
    };
    match owners.retire_envelope_uninstalled(envelope, remaining) {
        Ok((retirement, progress)) => Ok((retirement, built.checked_add(progress).map_err(plugin_retirement_fault)?)),
        Err((error, owners, envelope)) => {
            std::mem::forget((owners, envelope));
            Err(plugin_retirement_fault(error).with_retained_progress(built))
        }
    }
}

