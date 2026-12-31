//! 🤝️ The domain-neutral seam between a retained store initializer and the job that drives it.

use semio_os_store_engine::lifted_store::ArtifactStore;
use semio_os_spr::Mutation;
use semio_os_store_engine_owners::DocumentStoreOwners;
use semio_os_store_space_schema::ArtifactEnvelope;
use semio_framework_value::{ToValue, FromValue};
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::{RetirementDemand, ValueError};

/// 🏗️ Domain-owned persistent initializer for one completed envelope. A terminal
/// success retains exactly one fully prepared store until the wrapper takes it; fault/cancel may
/// become terminal only after the envelope and every partial owner have been cursor-retired.
///
/// 🔁️ The framework-default implementation is [`super::ReferenceArtifactStoreReplayInitializer`]; an app implements this trait
/// only when its document initialization is more than a ledger replay.
pub trait ArtifactStoreInitializationAuthority<P, M>: Send
where
    P: semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    /// ▶️ One bounded initializer turn under the job's retained wallet; `Ok(None)` means the turn could not afford an outcome.
    fn step<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure>;
    /// 🤝️ Resolves the semantic descriptor of an outcome this authority lent on `step`.
    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, ValueError>;
    /// 📈️ `(operations folded, operations to fold)` of the history this initializer replays; `(0, 0)` when it counts
    /// none.
    fn progress(&self) -> (u64, u64) {
        (0, 0)
    }
    /// 🔭️ Names where this initializer stands for the live stall report; reads no history.
    fn diagnostic(&self) -> String {
        let (folded, total) = self.progress();
        format!("folded={folded}/{total}")
    }
    /// 📏️ Quotes an indivisible next business step before the worker enters its callback.
    fn next_step_demands(&self) -> Result<RetirementDemand, ValueError> { Ok(Default::default()) }
    /// 🪙️ Quotes the smallest grant, items included, the next indivisible business step makes progress under; a host whose largest grant is below it can never run that step. Defaults to the physical quote with one item.
    fn next_step_floor(&self) -> Result<semio_framework_value::retained_clone::RetainedCloneGrant, ValueError> {
        let demand = self.next_step_demands()?;
        Ok(semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth })
    }
    /// 🧷️ Binds the replacement slot identity this initializer belongs to, so its staleness is judged against the store's current slot; an initializer without staleness semantics ignores it.
    fn bind_replacement(&mut self, _replacement: semio_framework_job::ReplacementIdentity) {}
    /// 📦️ Returns the original envelope and catalog when this authority cannot receive them.
    fn receive_original_envelope_with_owners(
        &mut self, envelope: ArtifactEnvelope<P, M>, owners: DocumentStoreOwners<P, M>,
    ) -> Result<(), (ArtifactEnvelope<P, M>, DocumentStoreOwners<P, M>)> {
        Err((envelope, owners))
    }
    /// 📐️ Quotes the scheduler floor for one archive head admission step.
    fn original_head_demand(&self) -> Result<semio_framework_value::retained_clone::RetainedCloneGrant, ValueError> {
        Err(ValueError::invariant("initializer does not admit a verified archive head"))
    }
    /// 📸️ Receives the archive head under the caller’s retained wallet.
    fn receive_original_head(
        &mut self, head: &mut Option<(usize, P)>, _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if head.is_none() { return Ok(true); }
        Err(ValueError::invariant("initializer does not admit a verified archive head").into())
    }
    fn request_cancel(&mut self);
    fn take_candidate(&mut self) -> Option<ArtifactStore<P, M>>;
    #[inline(never)]
    fn take_boxed_candidate(&mut self) -> Option<Box<ArtifactStore<P, M>>> {
        self.take_candidate().map(Box::new)
    }
    /// 📐️ Exact indivisible physical extent owed by the next retained close action.
    fn retirement_demands(&self, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError>;
    fn begin_close(&mut self);
    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>) -> Result<RetainedCloneStep,semio_framework_job::OriginalTurnFailure>;
    fn terminal_is_empty(&self) -> bool;
}
