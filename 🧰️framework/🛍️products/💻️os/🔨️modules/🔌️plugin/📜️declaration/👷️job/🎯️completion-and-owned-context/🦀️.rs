//! 🎯️ Completion and owned context of the tool job contract: the tool completion operations, the owned job snapshots and context, the context identity digest and the context operations. See [`super`].

use super::*;

impl<A: ArtifactApp> ArtifactToolCompletion<A> {
    /// 🪪️ Runs app-owned physical IO with the mounted operation's original lease and receipt.
    pub fn with_authoring_identity<T>(&self, operation: impl FnOnce(&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<T, Fault>) -> Result<T, Fault> {
        let mut owner = self.inner.try_lock_authoring().map_err(|_| plugin_sdk_fault("original app-owned effect authority is busy or poisoned"))?;
        owner.as_mut().ok_or_else(|| plugin_sdk_fault("app-owned creation requires its original mounted effect authority"))?.run(operation)
    }

    pub fn install_authoring_identity(&self, receipt: semio_framework_value::native_encoding::NativeEncodeContinuation, lease: &ToolCancellationLease) -> Result<(), Fault> {
        let mut owner = self.inner.try_lock_authoring().map_err(|_| plugin_sdk_fault("original app-owned effect authority is busy or poisoned"))?;
        if owner.is_some() { return Err(plugin_sdk_fault("original app-owned effect authority was already installed")); }
        *owner = Some(OriginalAuthoringEffect { receipt: Some(receipt), token: lease.cancel_token().clone(), publication: lease.publication_claim().clone(), progress: semio_framework_value::native_encoding::NativeEncodeProgress { completed: 0, total: 0, owned_bytes: 0 } });
        Ok(())
    }

    pub fn take_authoring_identity(&self) -> Result<Option<(semio_framework_value::native_encoding::NativeEncodeContinuation, semio_framework_value::native_encoding::NativeEncodeProgress)>, Fault> {
        let mut owner = self.inner.try_lock_authoring().map_err(|_| plugin_sdk_fault("original app-owned effect authority is busy or poisoned"))?;
        let Some(mut original) = owner.take() else { return Ok(None) };
        let receipt = original.receipt.take().ok_or_else(|| plugin_sdk_fault("original app-owned effect receipt is absent"))?;
        Ok(Some((receipt, original.progress)))
    }

    pub(crate) fn retirement_cursor(self)->crate::completion_retirement::CompletionRetirement<A>{crate::completion_retirement::CompletionRetirement::new(self.inner)}
    /// 🔎️ Compares genuine completion identity without exposing an Arc or Weak capability.
    fn same_original_cell(&self,other:&Self)->bool{self.inner.same_cell(&other.inner)}
    /// 🧪️ Creates a completion cell for an external artifact's registered factory laws.
    #[cfg(feature = "artifact-app-testing")]
    pub fn test_new() -> Self {
        Self::new()
    }

    /// 🧪️ Observes a factory result without granting production code completion consumption.
    #[cfg(feature = "artifact-app-testing")]
    pub fn test_take_emit(&self) -> Result<Option<ArtifactToolEmission<A>>, Fault> {
        self.take_emit()
    }

    pub fn new() -> Self {
        Self { inner: crate::completion_retirement::CompletionCell::new() }
    }

    pub fn has_mounted_consumer(&self) -> bool {
        self.inner.strong_count() > 1
    }

    #[expect(clippy::result_large_err, reason = "Refusal returns the original fixed-capacity input so its caller can retry or retire that exact owner without an extra allocation.")]
    pub fn complete(&self, emit: ArtifactMutationOutcome<A::Mutation, A::ConfigMutation, A::DraftMutation>, ephemeral: EphemeralEmit<A>) -> Result<(), ArtifactToolCompletionRejection<A>> {
        let mut value = match self.inner.try_lock() {
            Ok(value) => value,
            Err(_) => {
                return Err(ArtifactToolCompletionRejection { emit, ephemeral, fault: Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.media-completion-busy"), "media completion authority is busy or poisoned") });
            }
        };
        if value.is_some() || self.inner.publication_sealed() {
            return Err(ArtifactToolCompletionRejection { emit, ephemeral, fault: Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.duplicate-output"), "app-owned tool job attempted to complete more than once") });
        }
        *value = Some(ArtifactToolCompletionValue::Emit(emit.map_err(ArtifactCompletionFault::new), ephemeral));
        Ok(())
    }

    /// 📮️ Moves an original emission only after its caller funds both concrete headers and the publication flag.
    pub fn complete_emit_original(&self,source:&mut Option<(ArtifactMutationOutcome<A::Mutation,A::ConfigMutation,A::DraftMutation>,EphemeralEmit<A>)>,published:&mut bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if *published{
            if source.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"published original emission cannot be overwritten").into())}
            return Ok(true)
        }
        if source.is_none(){return Ok(false)}
        let copied=std::mem::size_of::<Option<ArtifactToolEmission<A>>>()+std::mem::size_of::<Option<ArtifactToolCompletionValue<A>>>()+std::mem::size_of::<bool>();
        let grant=cx.retained_grant();
        if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copied{return Ok(false)}
        let locked=self.inner.try_lock();cx.consume_fuel(1);
        let Ok(mut value)=locked else{return Ok(false)};
        if value.is_some()||self.inner.publication_sealed(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original emission completion receiver is occupied").into())}
        let(emit,ephemeral)=source.take().unwrap();
        *value=Some(ArtifactToolCompletionValue::Emit(emit.map_err(ArtifactCompletionFault::new),ephemeral));*published=true;
        let turn:semio_framework_value::RetainedWorkOutcome=semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})),work:0};
        semio_framework_job::receive_original_retained_work(cx,turn)?;
        Ok(true)
    }

    /// 📦️ Transfers one original archive media owner to its mounted completion.
    pub fn complete_archive_media_original(&self, source: &mut Option<(String, semio_framework::Media)>, published: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.inner.original_source_matches(cx) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "archive media completion changed its original source").into()); }
        if *published { return if source.is_none() { Ok(true) } else { Err(ValueError::invariant("published archive media was overwritten").into()) }; }
        if source.is_none() { return Ok(false); }
        let copied = std::mem::size_of_val(source) + std::mem::size_of::<Option<ArtifactToolCompletionValue<A>>>() + std::mem::size_of::<bool>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || cx.fuel_remaining() == 0 { return Ok(false); }
        let Ok(mut value) = self.inner.try_lock() else { return Ok(false) };
        if value.is_some() || self.inner.publication_sealed() { return Err(ValueError::invariant("archive media completion receiver is occupied").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        cx.consume_fuel(1);
        self.inner.seal_genesis();
        *value = Some(ArtifactToolCompletionValue::ArchiveMedia(source.take(), None, None));
        *published = true;
        Ok(true)
    }

    /// 🌱️ Transfers the original paged genesis to its exact mounted completion once.
    pub fn complete_genesis_original(&self, source: &mut Option<semio_os_kernel::os_vcs::io::binary::genesis::AdmittedArtifactGenesis<A::Snapshot>>, published: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.inner.genesis_source()!=Some((cx.operation(),cx.generation())) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original genesis completion changed its source operation").into());
        }
        if *published {
            if source.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"published original genesis cannot be overwritten").into()); }
            return Ok(true);
        }
        if source.is_none() { return Ok(false); }
        let copied = std::mem::size_of_val(source) + std::mem::size_of::<Option<ArtifactToolCompletionValue<A>>>() + std::mem::size_of::<bool>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
        let locked = self.inner.try_lock();
        cx.consume_fuel(1);
        let Ok(mut value) = locked else { return Ok(false) };
        if value.is_some() || self.inner.publication_sealed() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original genesis completion receiver is occupied").into());
        }
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;
        self.inner.seal_genesis();
        *value = Some(ArtifactToolCompletionValue::Genesis(source.take(),None));
        *published = true;
        Ok(true)
    }

    #[doc(hidden)]
    pub fn with_busy_test_lock<R>(&self, test: impl FnOnce() -> R) -> R {
        let _guard = self.inner.lock().expect("completion test lock");
        test()
    }

    /// 🎟️ Transfers the exact original download before the enclosing caller can refuse its receipt.
    pub fn complete_download_original(&self,source:&mut Option<ArtifactDownloadOutput>,published:&mut bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneProgress};
        cx.original_source_parent()?;
        if *published{if source.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original published download cannot overwrite its completion").into())}return Ok(true)}
        let Some(download)=source.as_ref()else{return Ok(false)};let metadata=download.filename.len().checked_add(download.mime_type.len()).and_then(|n|n.checked_add(download.encoding.as_ref().map_or(0,String::len))).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"original download metadata extent overflow"))?;
        if metadata>semio_plugin_decl_media::ARTIFACT_OUTPUT_METADATA_BYTES||download.mime_type.is_empty()||!download.chunks.is_sealed(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original download metadata or sealed output is invalid").into())}
        let copied=std::mem::size_of::<ArtifactDownloadOutput>()+std::mem::size_of::<EphemeralEmit<A>>()+std::mem::size_of::<bool>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copied{return Ok(false)}
        let Ok(mut value)=self.inner.try_lock()else{return Ok(false)};if value.is_some()||self.inner.publication_sealed(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original download completion receiver is occupied").into())}
        *value=Some(ArtifactToolCompletionValue::Download(Ok(source.take().unwrap()),EphemeralEmit::default()));*published=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;cx.consume_fuel(1);Ok(true)
    }
    /// 🪙️ Places the exact Source-bound download and held claim into the original completion cell.
    pub fn complete_claimed_download_original(&self, source:&mut Option<semio_plugin_decl_media::OriginalDownloadCustody>, published:&mut bool, cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::ValueError;
        if *published { return if source.is_none(){Ok(true)}else{Err(ValueError::invariant("claimed completion retained its input").into())}; }
        let owner=source.as_ref().ok_or_else(||ValueError::invariant("claimed download is missing"))?;
        if !owner.has_claim() || owner.is_closing(){return Err(ValueError::invariant("claimed completion requires live funded custody").into())}
        if cx.is_cancelled(){return Ok(false)}
        let Some(_gate)=crate::completion_retirement::claimed_cell_gate() else{return Ok(false)};
        let Ok(value)=self.inner.try_lock() else{return Ok(false)};
        if value.is_some()||self.inner.publication_sealed(){return Err(ValueError::invariant("claimed completion receiver is occupied").into())}
        let Ok(mut claimed)=self.inner.try_lock_claimed() else{return Ok(false)};
        if claimed.is_some(){return Err(ValueError::invariant("claimed completion slot is occupied").into())}
        let result=semio_plugin_decl_media::OriginalDownloadCustody::transfer(source,&mut *claimed,cx);
        if claimed.is_some(){self.inner.seal_claimed();*published=true;}
        result
    }
    /// 📬️ Reports a claimed publication even after the mounted receiver takes custody.
    pub fn claimed_download_published(&self)->bool{self.inner.claimed_sealed()}
    /// 🔎️ Reports whether the original claimed completion slot is ready, or busy.
    pub fn claimed_download_pending(&self)->Option<bool>{self.inner.try_lock_claimed().ok().map(|claimed|claimed.is_some())}
    /// 📤️ Takes the same original custody for the mounted receiver or cancellation rollback.
    pub fn take_claimed_download_original(&self, output:&mut Option<semio_plugin_decl_media::OriginalDownloadCustody>, cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Ok(mut claimed)=self.inner.try_lock_claimed() else{return Ok(false)};
        if claimed.is_none(){return Ok(false)}
        if cx.is_cancelled(){
            if let Some(owner)=claimed.as_mut(){owner.begin_close();}
            cx.with_original_retirement(|cx|semio_plugin_decl_media::OriginalDownloadCustody::transfer(&mut *claimed,output,cx))
        }else{
            semio_plugin_decl_media::OriginalDownloadCustody::transfer(&mut *claimed,output,cx)
        }
    }
    /// 📏️ Quotes the same retained custody before its original Source retirement.
    pub fn claimed_download_close_demand(&self,body:usize)->Result<Option<semio_framework_value::RetirementDemand>,ValueError>{
        use semio_framework_value::RetirementDemand;
        let Ok(claimed)=self.inner.try_lock_claimed() else{return Ok(Some(RetirementDemand{depth:1,..Default::default()}))};
        let Some(owner)=claimed.as_ref() else{return Ok(None)};
        if !owner.is_closing(){return Ok(Some(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()}))}
        if owner.terminal_is_empty(){return Ok(Some(RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_plugin_decl_media::OriginalDownloadCustody>>(),depth:1,..Default::default()}))}
        Ok(Some(if owner.claim_returned_to_scope(){owner.reserved_download_demand(body)?}else if owner.has_claim(){owner.claim_return_demand(body)?}else{owner.close_demand(body)?}))
    }
    /// 🧹️ Retires the exact claimed custody through its original Source before cell retirement.
    pub fn close_claimed_download_original(&self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand};
        let Ok(mut claimed)=self.inner.try_lock_claimed() else{return Ok(false)};
        let Some(owner)=claimed.as_mut() else{return Ok(true)};
        if !owner.is_closing(){let bytes=std::mem::size_of::<bool>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};if !cx.retained_work_can_enter(demand)||!cx.with_original_retirement(|cx|Ok(cx.charge_retirement_retained_item(bytes,0,0)?))?{return Ok(false)}owner.begin_close();return Ok(false)}
        if owner.claim_returned_to_scope(){owner.retire_reserved_download(cx)?;return Ok(false)}
        if owner.has_claim(){owner.return_claim_to_source(cx)?;return Ok(false)}
        if !owner.terminal_is_empty(){cx.with_original_retirement(|cx|owner.close_step(cx))?;return Ok(false)}
        let bytes=std::mem::size_of::<Option<semio_plugin_decl_media::OriginalDownloadCustody>>();
        let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(demand)||!cx.charge_work_unit(){return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;claimed.take();Ok(true)
    }

    /// 📨️ Transfers the original download and ephemeral owners together under the same paid turn.
    pub fn complete_download_with_ephemeral_original(&self, source: &mut Option<ArtifactDownloadOutput>, ephemeral: &mut Option<EphemeralEmit<A>>, published: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
        cx.original_source_parent()?;
        if *published { return if source.is_none() && ephemeral.is_none() { Ok(true) } else { Err(ValueError::invariant("published download cannot retain original inputs").into()) }; }
        let download = source.as_ref().ok_or_else(|| ValueError::invariant("original download is missing"))?;
        if ephemeral.is_none() { return Err(ValueError::invariant("original download ephemeral owner is missing").into()); }
        let metadata = download.filename.len().checked_add(download.mime_type.len()).and_then(|n| n.checked_add(download.encoding.as_ref().map_or(0, String::len))).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "original download metadata extent overflow"))?;
        if metadata > semio_plugin_decl_media::ARTIFACT_OUTPUT_METADATA_BYTES || download.mime_type.is_empty() || !download.chunks.is_sealed() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "original download metadata or sealed output is invalid").into()); }
        let copied = std::mem::size_of::<ArtifactDownloadOutput>() + std::mem::size_of::<EphemeralEmit<A>>() + std::mem::size_of::<bool>();
        let demand = RetirementDemand { copy_bytes: copied, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Ok(mut value) = self.inner.try_lock() else { return Ok(false); };
        if value.is_some() || self.inner.publication_sealed() { return Err(ValueError::invariant("original download completion receiver is occupied").into()); }
        if !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        *value = Some(ArtifactToolCompletionValue::Download(Ok(source.take().unwrap()), ephemeral.take().unwrap())); *published = true; Ok(true)
    }

    pub fn complete_download(&self,download:Result<ArtifactDownloadOutput,Fault>,ephemeral:EphemeralEmit<A>)->Result<(),ArtifactDownloadCompletionRejection<A>>{
        let mut value=match self.inner.try_lock(){Ok(value)=>value,Err(_)=>return Err(ArtifactDownloadCompletionRejection{download,ephemeral,fault:Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.tool-completion-busy"),"tool completion authority is busy or poisoned")})};
        if value.is_some()||self.inner.publication_sealed(){return Err(ArtifactDownloadCompletionRejection{download,ephemeral,fault:Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.duplicate-output"),"app-owned tool job attempted to complete more than once")})}
        *value=Some(ArtifactToolCompletionValue::Download(download.map_err(ArtifactCompletionFault::new),ephemeral));Ok(())
    }

    #[doc(hidden)]
    pub fn test_take_download(&self)->Result<Option<(Result<ArtifactDownloadOutput,Fault>,EphemeralEmit<A>)>,Fault>{
        let mut cell = self.inner.try_lock().map_err(|_| plugin_sdk_fault("tool completion authority is busy or poisoned"))?;
        match cell.as_ref() {
            Some(ArtifactToolCompletionValue::Download(..)) => {},
            None => return Ok(None),
            _ => return Err(Fault::from("expected original download completion")),
        }
        let Some(ArtifactToolCompletionValue::Download(output,ephemeral)) = cell.take() else { unreachable!() };
        Ok(Some((output.map_err(ArtifactCompletionFault::into_fault),ephemeral)))
    }

    pub fn take(&self) -> Result<Option<ArtifactToolCompletionValue<A>>, Fault> {
        self.inner.try_lock().map(|mut value| value.take()).map_err(|_| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.tool-completion-busy"), "tool completion authority is busy or poisoned"))
    }

    pub fn take_emit(&self) -> Result<Option<ArtifactToolEmission<A>>, Fault> {
        let mut cell = self.inner.try_lock().map_err(|_| plugin_sdk_fault("tool completion authority is busy or poisoned"))?;
        match cell.as_ref() {
            Some(ArtifactToolCompletionValue::Emit(..)) => {},
            None => return Ok(None),
            _ => return Err(plugin_sdk_fault("reserved emission receiver requires an emission completion")),
        }
        let Some(ArtifactToolCompletionValue::Emit(emit,ephemeral)) = cell.take() else { unreachable!() };
        Ok(Some((emit.map_err(ArtifactCompletionFault::into_fault),ephemeral)))
    }
}

/// 📸️ State snapshots retained together by one app-owned tool job.
pub struct ArtifactOwnedToolJobSnapshots<A: ArtifactApp> {
    pub children: std::sync::Arc<ChildContentView>,
    pub draft: std::sync::Arc<A::Draft>,
    pub transient: std::sync::Arc<A::Transient>,
    pub window_config: Option<WindowConfigSnapshot>,
    pub window_transient: Option<WindowTransientSnapshot>,
}

/// 🧬 Immutable app-owned state captured by the scheduler for one retained job lifetime.
pub struct ArtifactOwnedToolJobContext<A: ArtifactApp> {
    document_original_read: Option<semio_plugin_decl_original_read::DocumentOriginalReadAuthority>,
    presence_local: Option<store::os_store::snapshot_read::SnapshotRead<A::Presence>>,
    presence_peers: Option<std::sync::Arc<store::os_store::presence::PresencePeersRoot<A::Presence>>>,
    presence_peer_factory: Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<A::Presence>>>,
    pub app_instance_id: u32,
    pub view_state: Option<std::sync::Arc<ViewModel>>,
    pub canonical_base_revision: [u8; 32],
    pub draft_generation: u64,
    pub transient_generation: u64,
    pub children: std::sync::Arc<ChildContentView>,
    pub draft: ArtifactContextRoot<A::Draft>,
    pub transient: ArtifactContextRoot<A::Transient>,
    pub window_config: Option<WindowConfigSnapshot>,
    pub window_transient: Option<WindowTransientSnapshot>,
    source_capture_started: bool,
    draft_source_fault: Option<String>,
    transient_source_fault: Option<String>,
    refused_source_reads: [Option<store::os_store::snapshot_read::ErasedSnapshotRead>; 2],
    identity_digest: u64,
    tool_run: Option<ToolRunView>,
    original_tool_run:Option<semio_framework_tool_run_presentation::ToolRunCapturedView>,
    provisional: Vec<DslValue>,
    provisional_generation: u64,
    gesture: GestureCapture<A::Mutation>,
}

pub fn artifact_owned_tool_job_context_identity_digest(
    app_instance_id: u32,
    view_state: Option<&ViewModel>,
    canonical_base_revision: [u8; 32],
    draft_generation: u64,
    transient_generation: u64,
    children_digest: u64,
    windows: (Option<&WindowConfigSnapshot>, Option<&WindowTransientSnapshot>),
) -> u64 {
    let (window_config, window_transient) = windows;
    fn extend(mut digest: u64, bytes: impl IntoIterator<Item = u8>) -> u64 {
        for byte in bytes {
            digest = (digest ^ u64::from(byte)).wrapping_mul(0x1000_0000_01b3);
        }
        digest
    }

    let mut digest = extend(0xcbf2_9ce4_8422_2325, b"ARC-CONTEXT-4".iter().copied());
    digest = extend(digest, app_instance_id.to_le_bytes());
    digest = extend(digest, view_state.map(semio_framework_pack_json::to_json_string).unwrap_or_default().bytes());
    digest = extend(digest, canonical_base_revision);
    digest = extend(digest, draft_generation.to_le_bytes());
    digest = extend(digest, transient_generation.to_le_bytes());
    digest = extend(digest, children_digest.to_le_bytes());
    digest = extend(digest, [u8::from(window_config.is_some())]);
    if let Some(window) = window_config {
        for value in [window.window_id(), window.window_kind_id()] {
            digest = extend(digest, (value.len() as u64).to_le_bytes());
            digest = extend(digest, value.bytes());
        }
        digest = extend(digest, window.generation().to_le_bytes());
        digest = extend(digest, window.revision());
    }
    digest = extend(digest, [u8::from(window_transient.is_some())]);
    if let Some(window) = window_transient {
        for value in [window.window_id(), window.window_kind_id()] {
            digest = extend(digest, (value.len() as u64).to_le_bytes());
            digest = extend(digest, value.bytes());
        }
        digest = extend(digest, window.generation().to_le_bytes());
        digest = extend(digest, window.document_generation().to_le_bytes());
    }
    digest
}

impl<A: ArtifactApp> ArtifactOwnedToolJobContext<A> {
    /// 📖️ Reports whether the captured original read authority is already installed.
    pub fn has_document_original_read(&self)->bool{self.document_original_read.is_some()}
    /// 🪪️ Moves the captured original read authority into this context under one paid original unit.
    pub fn install_document_original_read(&mut self,authority:&mut Option<semio_plugin_decl_original_read::DocumentOriginalReadAuthority>,effect:&mut semio_framework_value::retained_clone::RetainedAllocationEffect<'_>)->Result<semio_framework_value::retained_clone::RetainedCloneStep,semio_framework_value::ValueError>{
        use semio_framework_value::retained_clone::RetainedCloneStep;
        if self.document_original_read.is_some(){return Ok(RetainedCloneStep::Complete(Default::default()))}
        if authority.is_none(){return Err(semio_framework_value::ValueError::invariant("original document read authority is absent"))}
        if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
        self.document_original_read=authority.take();
        Ok(RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_plugin_decl_original_read::DocumentOriginalReadAuthority>>(),..Default::default()}))
    }
    /// 📖️ Borrows captured original read authority only for its exact mounted operation.
    pub fn document_original_read(&self, operation:&semio_plugin_decl_views::AppOperationContext)->Option<&semio_plugin_decl_original_read::DocumentOriginalReadAuthority>{self.document_original_read.as_ref().filter(|authority|authority.matches(operation))}
    pub fn new(app_instance_id: u32, view_state: Option<std::sync::Arc<ViewModel>>, canonical_base_revision: [u8; 32], draft_generation: u64, transient_generation: u64, snapshots: ArtifactOwnedToolJobSnapshots<A>) -> Self {
        let ArtifactOwnedToolJobSnapshots { children, draft, transient, window_config, window_transient } = snapshots;
        let identity_digest =
            artifact_owned_tool_job_context_identity_digest(app_instance_id, view_state.as_deref(), canonical_base_revision, draft_generation, transient_generation, children.identity_digest(), (window_config.as_ref(), window_transient.as_ref()));
        Self {
            document_original_read: None,
            app_instance_id,
            view_state,
            canonical_base_revision,
            draft_generation,
            transient_generation,
            children,
            draft: ArtifactContextRoot::new(draft),
            transient: ArtifactContextRoot::new(transient),
            window_config,
            window_transient,
            source_capture_started: false,
            draft_source_fault: None,
            transient_source_fault: None,
            refused_source_reads: [None, None],
            identity_digest,
            tool_run: None,original_tool_run:None,
            presence_local: None,
            presence_peers: None,
            presence_peer_factory: None,
            provisional: Vec::new(),
            provisional_generation: 0,
            gesture: GestureCapture::detached(),
        }
    }

    /// 🧳️ Transfers every original captured field into its genuine known or unresolved owner group.
    pub(crate) fn into_retirement_parts(self)->crate::owned_context::ContextRetirementParts<A>{
        let Self{document_original_read,presence_local,presence_peers,presence_peer_factory,app_instance_id:_,view_state,canonical_base_revision:_,draft_generation:_,transient_generation:_,children,draft,transient,window_config,window_transient,source_capture_started:_,draft_source_fault,transient_source_fault,refused_source_reads,identity_digest:_,tool_run,original_tool_run,provisional,provisional_generation:_,gesture}=self;
        let (tool_run,tool_run_sources)=tool_run.map(|view|{let ToolRunView{tool_id,identity,state,provisional_entities,progress,payload}=view;(crate::owned_context::ContextToolRunMetadata{tool_id,identity,state,progress},crate::owned_context::ContextToolRunSources{entities:provisional_entities,payload})}).unzip();
        crate::owned_context::ContextRetirementParts{metadata:crate::owned_context::ContextOwnedFields{document_original_read,view_state:view_state.map(crate::owned_context::ContextViewLease::new),tool_run,original_tool_run,draft,transient,presence:presence_local.map(store::os_store::snapshot_read::SnapshotRead::into_erased),window_config,window_transient,provisional,gesture,refused_reads:refused_source_reads,transient_source_fault,draft_source_fault},residual:crate::owned_context::ContextOriginalResidual{children,peers:presence_peers,peer_factory:presence_peer_factory,tool_run:tool_run_sources}}
    }
    /// 🔗️ Captures the exact draft and transient source issuers while preserving every refusal.
    pub fn with_source_issuers(mut self,draft:&store::DraftStore<A::Draft,A::DraftMutation>,transient:&store::TransientStore<A::Transient,A::TransientMutation>)->Self {
        if self.source_capture_started{return self;}
        self.source_capture_started=true;
        match draft.snapshot_read(){Ok(read)=>{if let Err(read)=self.draft.bind(read){self.refused_source_reads[0]=Some(read.into_erased());}},Err(error)=>self.draft_source_fault=Some(format!("{error:?}"))}
        match transient.current_read(){Ok(read)=>{if let Err(read)=self.transient.bind(read){self.refused_source_reads[1]=Some(read.into_erased());}},Err(error)=>self.transient_source_fault=Some(error)}
        self
    }
    /// 🧪️ Ends a fixture-only context whose draft and transient roots were never bound to a Store issuer; false when either root holds an original issuer that must retire instead.
    pub fn forfeit_unissued(mut self)->bool{let draft=self.draft.forfeit_unissued();let transient=self.transient.forfeit_unissued();draft&&transient}
    /// 🪪️ Reports only successfully captured original source authority.
    pub fn source_issuers_ready(&self)->bool{self.source_capture_started&&self.draft_source_fault.is_none()&&self.transient_source_fault.is_none()&&self.refused_source_reads.iter().all(Option::is_none)&&self.draft.has_original_issuer()&&self.transient.has_original_issuer()}

    pub fn identity_digest(&self) -> u64 {
        self.identity_digest
    }

    /// 👥️ Retains the exact O(1) presence read authority for an app-owned worker stage.
    pub fn with_presence(mut self, local: store::os_store::snapshot_read::SnapshotRead<A::Presence>, peers: std::sync::Arc<store::os_store::presence::PresencePeersRoot<A::Presence>>, peer_factory: Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<A::Presence>>>) -> Self {
        self.presence_local = Some(local);
        self.presence_peers = Some(peers);
        self.presence_peer_factory = peer_factory;
        self
    }

    /// 👥️ Borrows immutable captured presence without projecting or granting publication authority.
    pub fn presence_view(&self) -> Option<PresenceView<'_, A::Presence>> {
        Some(PresenceView { local: self.presence_local.as_ref()?.get(), peers: PresencePeersView::new(self.presence_peers.as_deref()?) })
    }

    /// ⏯️ Binds the instance's tool run as of command admission (identity, state, provisional entities).
    pub fn with_tool_run(mut self, tool_run: Option<ToolRunView>) -> Self {
        self.tool_run = tool_run;
        self
    }

    /// ⏯️ The instance's tool run as of command admission, the identity a command targets a run action at —
    /// never a renderer-echoed cursor. Ephemeral local state, so it is not part of the identity digest.
    pub fn tool_run(&self) -> Option<&ToolRunView> {
        self.tool_run.as_ref()
    }

    /// 📸️ Retains a paid immutable original presentation for this command's lifetime.
    pub fn with_original_tool_run(mut self,view:Option<semio_framework_tool_run_presentation::ToolRunCapturedView>)->Self{self.original_tool_run=view;self}
    /// 🪟️ Borrows the same captured original pages and progress without a result copy.
    pub fn original_tool_run(&self)->Option<semio_framework_tool_run_presentation::ToolRunView<'_>>{self.original_tool_run.as_ref().map(|view|view.borrowed_view())}
    /// 📸️ Duplicates the captured run, if present, with the caller funding its retained ownership.
    pub fn duplicate_original_tool_run(&self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<(semio_framework_tool_run_presentation::ToolRunCapturedView,semio_framework_value::RetainedCloneProgress)>,semio_framework_value::ValueError>{self.original_tool_run.as_ref().map(|view|view.duplicate(effect)).transpose()}

    /// 📐️ Quotes borrowing this command’s immutable solver payload for paid parsing.
    pub fn original_tool_payload_json_quote(&self) -> Result<Option<(semio_framework_value::RetirementDemand, u64)>, semio_framework_value::ValueError> {
        self.original_tool_run.as_ref().map(semio_plugin_decl_projection::CapturedPayloadJsonSource::capture_quote).transpose().map(Option::flatten)
    }

    /// 🧷️ Retains the exact captured run in a stable-address byte source.
    pub fn retain_original_tool_payload_json(&self, identity: semio_framework_tool_run::ToolRunIdentity, publication: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<Option<(Box<semio_plugin_decl_projection::CapturedPayloadJsonSource>, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        match self.original_tool_run.as_ref() {
            Some(original) => semio_plugin_decl_projection::CapturedPayloadJsonSource::capture(original, identity, publication, effect),
            None => semio_framework_value::RetainedWorkOutcome { result: Ok(None), work: 0 },
        }
    }


    /// 🪞️ Binds the instance's open continuous-tool transactions as of command admission: every open press's and
    /// run's provisional leaves in value form (overlay fold order) and the overlay generation. Ephemeral local state,
    /// folded into the identity digest so a job captured on another overlay is never mistaken for this one.
    pub fn with_provisional(mut self, provisional: Vec<DslValue>, generation: u64) -> Self {
        self.identity_digest = (self.identity_digest ^ generation).wrapping_mul(0x1000_0000_01b3);
        self.provisional = provisional;
        self.provisional_generation = generation;
        self
    }

    /// 🪞️ The provisional leaves a derived view (a preview a retained job evaluates) folds onto the committed
    /// snapshot it was handed, so it follows an open scrub or typing run instead of freezing until the release;
    /// empty while nothing is open. Commands decide over the committed document and never read it.
    pub fn provisional(&self) -> &[DslValue] {
        &self.provisional
    }

    /// 🔢️ The overlay generation as of admission: it moves on every tick, release and zero-trace abort.
    pub fn provisional_generation(&self) -> u64 {
        self.provisional_generation
    }

    /// 🎰️ Binds the dispatching window's gesture slot as of command admission (design §22.10). Ephemeral local tool
    /// state, so it is not part of the identity digest.
    pub fn with_gesture(mut self, gesture: GestureCapture<A::Mutation>) -> Self {
        self.gesture = gesture;
        self
    }

    /// 🖐️ The dispatching window's gesture slot: a streamed tool drives its window's ONE gesture through it
    /// (`GestureSlot::drive`) instead of persisting a gesture of its own; the runtime keeps what the dispatch decided
    /// when it publishes and ends the gesture on host facts.
    pub fn gesture(&self) -> &GestureSlot<A::Mutation> {
        &self.gesture
    }
}

