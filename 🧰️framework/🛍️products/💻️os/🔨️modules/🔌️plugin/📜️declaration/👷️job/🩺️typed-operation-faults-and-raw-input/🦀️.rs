//! 🩺️ Typed operation faults and raw input of the tool job contract: the bounded fault page, the completion value and result lane, the authoring effect, the completion and raw input records and the completion rejections. See [`super`].

use super::*;

pub use semio_plugin_decl_tool_records::{
    ArtifactBoundedToolFault, TYPED_OPERATION_FAULT_BYTES, TYPED_OPERATION_FAULT_PAGE_BYTES,
    decode_typed_operation_fault_page,
};

#[derive(semio_framework_value::RetireOwned)]
pub enum ArtifactToolCompletionValue<A: ArtifactApp> {
    Emit(ArtifactMutationOutcome<<A as ArtifactApp>::Mutation, <A as ArtifactApp>::ConfigMutation, <A as ArtifactApp>::DraftMutation, ArtifactCompletionFault>, EphemeralEmit<A>),
    Download(Result<ArtifactDownloadOutput, ArtifactCompletionFault>, EphemeralEmit<A>),
    #[doc(hidden)]
    Genesis(Option<semio_os_kernel::os_vcs::io::binary::genesis::AdmittedArtifactGenesis<A::Snapshot>>, Option<(u64,u64)>),
    ArchiveMedia(Option<(String, semio_framework::Media)>, Option<semio_os_kernel::DocumentArchivePack>, Option<u64>),
}

pub use semio_framework_actor::typed_operation_page::TypedOperationResultLane;

pub use semio_plugin_decl_tool_records::OriginalAuthoringEffect;

/// 📬️ Operation-owned completion cell shared by an app factory's job and the exact framework
/// commit path. It is single-assignment and consumed exactly once after freshness validation.
pub struct ArtifactToolCompletion<A: ArtifactApp> {
    #[doc(hidden)]
    pub inner: crate::completion_retirement::CompletionCell<A>,

}

/// 🧬️ Shared retained raw-page lease. Application jobs may inspect one page per step;
/// the mounted operation keeps the sole close authority until every job clone is returned.
#[derive(Clone)]
pub struct ArtifactToolRawInput {
    pub(super) inner: std::sync::Arc<std::sync::Mutex<Option<semio_framework::action_bus::RetainedToolWireInput>>>,
}

impl ArtifactToolRawInput {
    pub fn new(input: semio_framework::action_bus::RetainedToolWireInput) -> Self {
        Self { inner: std::sync::Arc::new(std::sync::Mutex::new(Some(input))) }
    }

    pub fn transferred_to_factory() -> Self {
        Self { inner: std::sync::Arc::new(std::sync::Mutex::new(None)) }
    }

    pub fn page<R>(&self, index: usize, read: impl FnOnce(Option<&[u8]>) -> R) -> Result<R, Fault> {
        let input = self.inner.try_lock().map_err(|_| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.raw-page-busy"), "typed-operation raw page owner is busy or poisoned"))?;
        Ok(read(input.as_ref().and_then(|input| input.page(index))))
    }

    pub fn page_count(&self) -> Result<usize, Fault> {
        let input = self.inner.try_lock().map_err(|_| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.raw-page-busy"), "typed-operation raw page owner is busy or poisoned"))?;
        Ok(input.as_ref().map_or(0, semio_framework::action_bus::RetainedToolWireInput::page_count))
    }

    /// 📏️ Quotes releasing the retained raw page backing whole; a held or busy lease quotes nothing.
    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> {
        if std::sync::Arc::strong_count(&self.inner) != 1 {
            return Ok(RetirementDemand::default());
        }
        let Ok(input) = self.inner.try_lock() else { return Ok(RetirementDemand::default()) };
        let Some(owner) = input.as_ref() else { return Ok(RetirementDemand::default()) };
        Ok(RetirementDemand { copy_bytes: owner.next_close_copy_byte_demand()?, capacity_bytes: owner.next_close_capacity_byte_demand(0)?, release_bytes: owner.next_close_release_byte_demand()?, depth: owner.next_close_depth_demand()? })
    }

    pub fn close_step(&self, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, Fault> {
        if std::sync::Arc::strong_count(&self.inner) != 1 {
            return Ok(PluginLifecycleStep::Blocked { reason: "typed-operation raw page lease remains held by its app-owned decoder job" });
        }
        let mut input = self.inner.try_lock().map_err(|_| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.raw-page-busy"), "typed-operation raw page owner is busy or poisoned"))?;
        let Some(owner) = input.as_mut() else { return Ok(PluginLifecycleStep::Complete(Default::default())) };
        let step = owner.close_step(grant).map_err(semio_plugin_ownership::bounded_ownership::plugin_retirement_fault)?;
        if owner.terminal_is_empty() {
            *input = None;
        }
        match step {
            InteractiveJobCloseStep::Pending { progress } => Ok(PluginLifecycleStep::Progress(progress)),
            InteractiveJobCloseStep::Blocked => Ok(PluginLifecycleStep::Blocked { reason: "typed-operation raw page close is blocked" }),
            InteractiveJobCloseStep::Complete { progress } => Ok(PluginLifecycleStep::Complete(progress)),
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        std::sync::Arc::strong_count(&self.inner) == 1 && std::sync::Arc::weak_count(&self.inner) == 0 && self.inner.try_lock().is_ok_and(|input| input.is_none())
    }
}

impl<A: ArtifactApp> Clone for ArtifactToolCompletion<A> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

pub struct ArtifactDownloadCompletionRejection<A:ArtifactApp>{pub download:Result<ArtifactDownloadOutput,Fault>,pub ephemeral:EphemeralEmit<A>,pub fault:Fault}

impl<A:ArtifactApp> std::fmt::Debug for ArtifactDownloadCompletionRejection<A>{fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result{formatter.debug_struct("ArtifactDownloadCompletionRejection").field("fault",&self.fault).finish_non_exhaustive()}}

pub struct ArtifactToolCompletionRejection<A: ArtifactApp> {
    pub emit: ArtifactMutationOutcome<A::Mutation, A::ConfigMutation, A::DraftMutation>,
    pub ephemeral: EphemeralEmit<A>,
    pub fault: Fault,
}

impl<A: ArtifactApp> std::fmt::Debug for ArtifactToolCompletionRejection<A> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ArtifactToolCompletionRejection").field("fault", &self.fault).finish_non_exhaustive()
    }
}
