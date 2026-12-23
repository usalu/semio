//! 📤️ Paid STEP string handoff into the original segmented download owner.
use semio_framework_job::{Generation, InteractiveJobCloseStep, OperationId, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};

/// 🪜 Outcome of one bounded original output turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadOutputStep { Pending, Progress, Ready }

#[derive(Clone, Copy, PartialEq, Eq)]
struct SourceIdentity { operation: OperationId, generation: Generation, parent: usize, recipient: usize, cancel: usize, clock: usize, epoch: Option<u64> }
impl SourceIdentity {
    fn read(cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        Ok(Self { operation: cx.operation(), generation: cx.generation(), parent: cx.original_source_parent()?.source_identity()?, recipient: cx.original_recipient_identity(), cancel: cx.original_cancel_token() as *const _ as usize, clock: cx.clock_source() as usize, epoch: cx.original_source_epoch() })
    }
}

#[derive(semio_framework_value::RetireOwned)]
struct Owners { source: String, chunks: Option<ArtifactOutputChunks>, page: Option<Vec<u8>>, filename: String, mime: String }

fn metadata_supported(filename: &str, mime: &str) -> bool {
    matches!((filename, mime), ("geometry.step", "application/step") | ("geometry.ifc", "application/x-step"))
}

/// 🧺 Retains the exact source and host queue until transfer or paid retirement.
pub struct DownloadOutputHandoff { owners: ControlledRetirement<Owners>, identity: SourceIdentity, filename: &'static str, mime: &'static str, offset: usize, queue_backing: usize, release_limit: usize, published_release: Option<usize>, claim_birth: semio_framework_job::original_return_source::OriginalSourceStockSlotBirth, claim_slot: Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>, sealed: bool, closing: bool }
impl DownloadOutputHandoff {
    /// 📥 Admits the already-funded source and host queue without replacing either on denial.
    pub fn admit_named(source: &mut Option<String>, chunks: &mut Option<ArtifactOutputChunks>, output: &mut Option<Self>, filename: &'static str, mime: &'static str, maximum: usize, release_limit: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let identity = SourceIdentity::read(cx)?;
        if let Some(owner) = output.as_ref() { return if owner.identity == identity && owner.filename == filename && owner.mime == mime && source.is_none() && chunks.is_none() { Ok(true) } else { Err(ValueError::invariant("STEP output receiver is occupied or authority changed").into()) }; }
        let text = source.as_ref().ok_or_else(|| ValueError::invariant("STEP output source is missing"))?;
        let queue = chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output queue is missing"))?;
        if !metadata_supported(filename, mime) || maximum == 0 || maximum > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES || text.is_empty() || text.len() > maximum || queue.bytes() != 0 || queue.is_sealed() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "STEP output exceeds its original bounds or queue is not empty").into());
        }
        let Some(demand) = Self::admission_demand(text, queue)? else { return Ok(false); };
        let queue_backing = demand.release_bytes - text.capacity();
        if demand.release_bytes > release_limit || demand.release_bytes > cx.original_source_total_grant().maximum_release_bytes {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "STEP output seed exceeds original release authority").into());
        }
        if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        let owner = Owners { source: source.take().unwrap(), chunks: chunks.take(), page: None, filename: String::new(), mime: String::new() };
        *output = Some(Self { owners: ControlledRetirement::new(owner).unwrap_or_else(|_| unreachable!()), identity, filename, mime, offset: 0, queue_backing, release_limit, published_release: None, claim_birth: Default::default(), claim_slot: None, sealed: false, closing: false });
        Ok(true)
    }
    /// 📏 Quotes the text and empty queue placement before the worker takes ownership.
    pub(crate) fn admission_demand(source: &String, chunks: &ArtifactOutputChunks) -> Result<Option<RetirementDemand>, ValueError> {
        let Some((queue_close, _)) = chunks.drained_close_demands() else { return Ok(None); };
        let release_bytes = source.capacity().checked_add(queue_close.release_bytes).ok_or_else(|| ValueError::invariant("STEP output seed release overflow"))?;
        Ok(Some(RetirementDemand {
            copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<ArtifactOutputChunks>>(),
            release_bytes, depth: 1, ..Default::default()
        }))
    }

    fn download_demand(&self, owners: &Owners) -> Result<RetirementDemand, ValueError> {
        let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output was already transferred"))?;
        let release_bytes = chunks.bytes().div_ceil(ArtifactOutputChunks::CHUNK_BYTES).checked_mul(ArtifactOutputChunks::CHUNK_BYTES)
            .and_then(|bytes| bytes.checked_add(self.queue_backing))
            .and_then(|bytes| bytes.checked_add(owners.source.capacity()))
            .and_then(|bytes| bytes.checked_add(owners.filename.capacity()))
            .and_then(|bytes| bytes.checked_add(owners.mime.capacity()))
            .ok_or_else(|| ValueError::invariant("STEP download release extent overflow"))?;
        Ok(RetirementDemand {
            copy_bytes: std::mem::size_of::<ArtifactDownloadOutput>() + 2 * std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<ArtifactOutputChunks>>(),
            release_bytes, depth: 1, ..Default::default()
        })
    }

    /// 📬 Quotes each original publication handoff without consuming a Source claim.
    pub(crate) fn publication_demand(&self, raw: bool, staged: bool, joined: Option<&semio_plugin::app::OriginalDownloadCustody>, ready: bool, body: usize) -> Result<RetirementDemand, ValueError> {
        type Custody = semio_plugin::app::OriginalDownloadCustody;
        let transfer = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Custody>>(), depth: 1, ..Default::default() };
        if ready || staged { return Ok(transfer); }
        if raw {
            return Ok(RetirementDemand {
                copy_bytes: std::mem::size_of::<Custody>() + std::mem::size_of::<Option<ArtifactDownloadOutput>>() + std::mem::size_of::<Option<semio_framework_job::OriginalCallerSourceLoan>>(),
                depth: 1, ..Default::default()
            });
        }
        let Some(joined) = joined else {
            return self.download_demand(self.owners.original().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?);
        };
        if !joined.has_claim() && self.claim_slot.is_none() { return Ok(self.claim_birth.demand()); }
        if !self.owners.terminal_is_empty() || !self.claim_birth.terminal_is_empty() { return self.close_demands(body); }
        if let Some(slot) = &self.claim_slot {
            return Ok(if slot.has_resident_claim() {
                self.rollback_claim_demand().expect("loaded STEP claim")
            } else {
                slot.return_scope_demand()
            });
        }
        Ok(transfer)
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.identity != SourceIdentity::read(cx)? { return Err(ValueError::invariant("STEP output requires its original source and recipient").into()); }
        Ok(())
    }
    fn metadata_next(owners: &Owners, filename: &'static str, mime: &'static str) -> Option<&'static str> {
        if owners.filename.is_empty() { Some(filename) } else if owners.mime.is_empty() { Some(mime) } else { None }
    }
    fn metadata_release(owners: &Owners, queue_backing: usize, next: usize) -> Result<usize, ValueError> {
        let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output queue is missing"))?;
        chunks.bytes().div_ceil(ArtifactOutputChunks::CHUNK_BYTES).checked_mul(ArtifactOutputChunks::CHUNK_BYTES)
            .and_then(|bytes| bytes.checked_add(queue_backing))
            .and_then(|bytes| bytes.checked_add(owners.source.capacity()))
            .and_then(|bytes| bytes.checked_add(owners.filename.capacity()))
            .and_then(|bytes| bytes.checked_add(owners.mime.capacity()))
            .and_then(|bytes| bytes.checked_add(next))
            .ok_or_else(|| ValueError::invariant("STEP metadata release extent overflow"))
    }
    /// 📏 Reports how many original bytes have been copied to pages.
    pub fn copied(&self) -> usize { self.offset }
    /// 📏 Quotes the next page, bounded copy, original push or seal turn.
    pub fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.closing { return Ok(Default::default()); }
        let owners = self.owners.original().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?;
        if self.sealed {
            let Some(next) = Self::metadata_next(owners, self.filename, self.mime) else { return Ok(Default::default()); };
            let release = Self::metadata_release(owners, self.queue_backing, next.len())?;
            return Ok(if release > self.release_limit { RetirementDemand { depth: 1, ..Default::default() } } else { RetirementDemand { copy_bytes: std::mem::size_of::<String>() + next.len(), capacity_bytes: next.len(), release_bytes: next.len(), depth: 1, ..Default::default() } });
        }
        if owners.page.as_ref().is_some_and(|page| page.len() == ArtifactOutputChunks::CHUNK_BYTES || self.offset == owners.source.len() && !page.is_empty()) {
            let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output queue is missing"))?;
            let demand = chunks.next_original_push_demands().unwrap_or_default();
            let release = chunks.bytes().div_ceil(ArtifactOutputChunks::CHUNK_BYTES).checked_add(1).and_then(|pages| pages.checked_mul(ArtifactOutputChunks::CHUNK_BYTES)).and_then(|bytes| bytes.checked_add(owners.source.capacity())).and_then(|bytes| bytes.checked_add(self.queue_backing)).and_then(|bytes| bytes.checked_add(demand.capacity_bytes)).ok_or_else(|| ValueError::invariant("STEP output queue release extent overflow"))?;
            return Ok(if release > self.release_limit { RetirementDemand { depth: 1, ..Default::default() } } else { demand });
        }
        if self.offset == owners.source.len() { return Ok(ArtifactOutputChunks::original_seal_demands()); }
        let Some(page) = owners.page.as_ref() else {
            let size = ArtifactOutputChunks::CHUNK_BYTES;
            let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output queue is missing"))?;
            let release = chunks.bytes().div_ceil(size).checked_add(1).and_then(|pages| pages.checked_mul(size)).and_then(|bytes| bytes.checked_add(owners.source.capacity())).and_then(|bytes| bytes.checked_add(self.queue_backing)).ok_or_else(|| ValueError::invariant("STEP output release extent overflow"))?;
            return Ok(if release > self.release_limit { RetirementDemand { depth: 1, ..Default::default() } } else { RetirementDemand { copy_bytes: std::mem::size_of::<Vec<u8>>(), capacity_bytes: size, release_bytes: size, depth: 1, ..Default::default() } });
        };
        Ok(RetirementDemand { copy_bytes: (owners.source.len() - self.offset).min(ArtifactOutputChunks::CHUNK_BYTES - page.len()).min(64), depth: 1, ..Default::default() })
    }
    /// ⏭️ Funds one exact page allocation, bounded copy, push or seal.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<DownloadOutputStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STEP output cancelled").into()); }
        if self.sealed {
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?;
            let Some(next) = Self::metadata_next(owners, self.filename, self.mime) else { return Ok(DownloadOutputStep::Ready); };
            let release = Self::metadata_release(owners, self.queue_backing, next.len())?;
            if release > self.release_limit || release > cx.original_source_total_grant().maximum_release_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "STEP metadata exceeds original release authority").into()); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<String>() + next.len(), capacity_bytes: next.len(), release_bytes: next.len(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(DownloadOutputStep::Pending); }
            let layout = std::alloc::Layout::array::<u8>(next.len()).map_err(|_| ValueError::invariant("STEP metadata layout exceeds bounds"))?;
            let pointer = unsafe { std::alloc::alloc(layout) };
            if pointer.is_null() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "STEP metadata allocation failed").into()); }
            let mut value = unsafe { String::from_utf8_unchecked(Vec::from_raw_parts(pointer, 0, next.len())) };
            value.push_str(next);
            if owners.filename.is_empty() { owners.filename = value; } else { owners.mime = value; }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: next.len(), ..Default::default() })?;
            return Ok(DownloadOutputStep::Progress);
        }
        let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?;
        let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output queue is missing"))?;
        if owners.page.as_ref().is_some_and(|page| page.len() == ArtifactOutputChunks::CHUNK_BYTES || self.offset == owners.source.len() && !page.is_empty()) {
            let Some(demand) = chunks.next_original_push_demands() else { return Ok(DownloadOutputStep::Pending); };
            let retained = chunks.bytes().div_ceil(ArtifactOutputChunks::CHUNK_BYTES).checked_add(1).and_then(|pages| pages.checked_mul(ArtifactOutputChunks::CHUNK_BYTES)).and_then(|bytes| bytes.checked_add(owners.source.capacity())).and_then(|bytes| bytes.checked_add(self.queue_backing)).and_then(|bytes| bytes.checked_add(demand.capacity_bytes)).ok_or_else(|| ValueError::invariant("STEP output queue release extent overflow"))?;
            if retained > self.release_limit || retained > cx.original_source_total_grant().maximum_release_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "STEP output cannot retain its queue within original release authority").into()); }
            if !cx.retained_work_can_enter(demand) { return Ok(DownloadOutputStep::Pending); }
            let before = cx.retained_progress().retained_capacity_bytes;
            let mut loan = cx.retained_grant();
            loan.maximum_copy_bytes = demand.copy_bytes;
            loan.maximum_capacity_bytes = demand.capacity_bytes;
            loan.maximum_release_bytes = demand.release_bytes;
            let pushed = cx.with_retained_loan(loan, |cx| chunks.push_original(&mut owners.page, None, cx))?;
            self.queue_backing = self.queue_backing.checked_add(cx.retained_progress().retained_capacity_bytes.checked_sub(before).ok_or_else(|| ValueError::invariant("STEP output queue capacity regressed"))?).ok_or_else(|| ValueError::invariant("STEP output queue capacity overflow"))?;
            return Ok(if pushed { DownloadOutputStep::Progress } else { DownloadOutputStep::Pending });
        }
        if self.offset == owners.source.len() {
            if chunks.seal_original(cx)? { self.sealed = true; return Ok(DownloadOutputStep::Progress); }
            return Ok(DownloadOutputStep::Pending);
        }
        if owners.page.is_none() {
            let size = ArtifactOutputChunks::CHUNK_BYTES;
            let pages = chunks.bytes().div_ceil(size).checked_add(1).ok_or_else(|| ValueError::invariant("STEP output page count overflow"))?;
            let release = pages.checked_mul(size).and_then(|bytes| bytes.checked_add(owners.source.capacity())).and_then(|bytes| bytes.checked_add(self.queue_backing)).ok_or_else(|| ValueError::invariant("STEP output release extent overflow"))?;
            if release > self.release_limit || release > cx.original_source_total_grant().maximum_release_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "STEP output cannot retain its pages within original release authority").into()); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Vec<u8>>(), capacity_bytes: size, release_bytes: size, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(DownloadOutputStep::Pending); }
            let layout = std::alloc::Layout::array::<u8>(size).map_err(|_| ValueError::invariant("STEP page layout exceeds bounds"))?;
            let pointer = unsafe { std::alloc::alloc(layout) };
            if pointer.is_null() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "STEP output page allocation failed").into()); }
            owners.page = Some(unsafe { Vec::from_raw_parts(pointer, 0, size) });
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: size, ..Default::default() })?;
            return Ok(DownloadOutputStep::Progress);
        }
        let page = owners.page.as_mut().unwrap();
        let count = (owners.source.len() - self.offset).min(ArtifactOutputChunks::CHUNK_BYTES - page.len()).min(64).min(cx.retained_grant().maximum_copy_bytes);
        let demand = RetirementDemand { copy_bytes: count, depth: 1, ..Default::default() };
        if count == 0 || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(DownloadOutputStep::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })?;
        page.extend_from_slice(&owners.source.as_bytes()[self.offset..self.offset + count]); self.offset += count;
        Ok(DownloadOutputStep::Progress)
    }
    /// 📤 Transfers the sealed original queue and paid STEP metadata into one download owner.
    pub fn take_download(&mut self, source: &semio_framework_job::OriginalCallerSourceLoan, output: &mut Option<ArtifactDownloadOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        source.validate_context(cx)?;
        self.take_completion(output, cx)
    }
    /// 🧾️ Quotes the turn that assembles the sealed queue into the command's download.
    pub(crate) fn completion_demand(&self) -> Result<RetirementDemand, ValueError> {
        self.download_demand(self.owners.original().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?)
    }
    /// 📨️ Transfers the sealed queue and paid metadata into the download the retained command completes with.
    pub(crate) fn take_completion(&mut self, output: &mut Option<ArtifactDownloadOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || cx.is_cancelled() || output.is_some() { return Err(ValueError::invariant("STEP output cannot transfer to this recipient").into()); }
        if !self.sealed { return Ok(false); }
        let owners = self.owners.original().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?;
        let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("STEP output was already transferred"))?;
        let name = &owners.filename;
        let media = &owners.mime;
        if name.as_str() != self.filename || media.as_str() != self.mime || !chunks.is_sealed() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "STEP download metadata or queue is invalid").into()); }
        let demand = self.download_demand(owners)?;
        let release = demand.release_bytes;
        if release > self.release_limit || release > cx.original_source_total_grant().maximum_release_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "STEP download exceeds original release authority").into()); }
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("STEP output owner is closed"))?;
        self.published_release = Some(release.checked_sub(owners.source.capacity()).ok_or_else(|| ValueError::invariant("STEP download source liability underflow"))?);
        *output = Some(ArtifactDownloadOutput { filename: std::mem::take(&mut owners.filename), mime_type: std::mem::take(&mut owners.mime), encoding: None, chunks: owners.chunks.take().unwrap(), media_export_handle: None, media_export_metadata: None, notices: Vec::new() });
        Ok(true)
    }
    /// 📏️ Returns measured queue, page and metadata release bytes at publication.
    pub fn published_release(&self) -> Option<usize> { self.published_release }
    /// 📦 Advances the original queue, Source loan and coupled custody through separately paid publication turns.
    pub fn publish_custody(&mut self, loan: &mut Option<semio_framework_job::OriginalCallerSourceLoan>, download: &mut Option<ArtifactDownloadOutput>, staged: &mut Option<semio_plugin::app::OriginalDownloadCustody>, output: &mut Option<semio_plugin::app::OriginalDownloadCustody>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if output.is_some() { return Err(ValueError::invariant("STEP publication recipient is occupied").into()); }
        if staged.is_some() {
            if loan.is_some() || download.is_some() { return Err(ValueError::invariant("STEP publication has duplicate original owners").into()); }
            if cx.is_cancelled() {
                staged.as_mut().unwrap().begin_close();
                return cx.with_original_retirement(|cx|semio_plugin::app::OriginalDownloadCustody::transfer(staged, output, cx));
            }
            return semio_plugin::app::OriginalDownloadCustody::transfer(staged, output, cx);
        }
        let source = loan.as_ref().ok_or_else(|| ValueError::invariant("STEP publication Source loan is missing"))?;
        if download.is_some() {
            if cx.is_cancelled() {
                cx.with_original_retirement(|cx|semio_plugin::app::OriginalDownloadCustody::admit_close(download, loan, staged, cx))?;
            } else {
                semio_plugin::app::OriginalDownloadCustody::admit(download, loan, staged, cx)?;
            }
            return Ok(false);
        }
        if cx.is_cancelled() { return Ok(false); }
        self.take_download(source, download, cx)?;
        Ok(false)
    }
    /// 🌱️ Advances the producer-owned preborn claim slot without moving the original scope on refusal.
    fn advance_claim_slot(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;
        if self.claim_slot.is_some(){return Ok(true)}
        if cx.is_cancelled(){return Ok(false)}
        let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|self.claim_birth.advance(&mut self.claim_slot,effect))? else{return Ok(false)};
        cx.consume_work(work);cx.consume_retained(turn?.progress())?;Ok(self.claim_slot.is_some())
    }
    fn close_claim_birth(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|self.claim_birth.cancel(effect))? else{return Ok(InteractiveJobCloseStep::Blocked)};
        cx.consume_work(work);let progress=turn?.progress();cx.consume_retained(progress)?;Ok(InteractiveJobCloseStep::Pending{progress})
    }
    fn close_empty_claim_slot(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        let Some(slot)=self.claim_slot.as_mut() else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})};
        if slot.has_resident_claim(){return Ok(InteractiveJobCloseStep::Blocked)}
        if !slot.terminal_is_empty(){
            let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|slot.close(effect))? else{return Ok(InteractiveJobCloseStep::Blocked)};
            cx.consume_work(work);let progress=turn?.progress();cx.consume_retained(progress)?;return Ok(InteractiveJobCloseStep::Pending{progress})
        }
        let bytes=std::mem::size_of::<Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(d)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(InteractiveJobCloseStep::Blocked)}
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};self.claim_slot.take();Ok(InteractiveJobCloseStep::Pending{progress})
    }
    /// 🪙️ Publishes the original pages, Source loan and live claim together through paid turns.
    pub fn publish_claimed_custody(
        &mut self,
        loan: &mut Option<semio_framework_job::OriginalCallerSourceLoan>,
        download: &mut Option<ArtifactDownloadOutput>,
        staged: &mut Option<semio_plugin::app::OriginalDownloadCustody>,
        joined: &mut Option<semio_plugin::app::OriginalDownloadCustody>,
        output: &mut Option<semio_plugin::app::OriginalDownloadCustody>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if output.is_some() { return Err(ValueError::invariant("STEP claimed publication recipient is occupied").into()); }
        if joined.is_none() {
            self.publish_custody(loan, download, staged, joined, cx)?;
            return Ok(false);
        }
        let owner = joined.as_mut().unwrap();
        if cx.is_cancelled() { owner.begin_close(); }
        if !owner.has_claim() && !cx.is_cancelled() && self.claim_slot.is_none() {
            self.advance_claim_slot(cx)?;
            return Ok(false);
        }
        if !self.owners.terminal_is_empty() || !self.claim_birth.terminal_is_empty() {
            self.begin_close();
            cx.with_original_retirement(|cx|self.close_step(cx))?;
            return Ok(false);
        }
        if !owner.has_claim() {
            if let Some(slot)=self.claim_slot.as_ref() {
                if cx.is_cancelled() && !slot.has_resident_claim() {
                    cx.with_original_retirement(|cx|self.close_empty_claim_slot(cx))?;
                    return Ok(false);
                }
                let minimum = self.published_release.ok_or_else(|| ValueError::invariant("STEP output release liability is missing"))?;
                if !slot.has_resident_claim() {
                    cx.take_original_scope_stock(self.claim_slot.as_mut().unwrap(),minimum)?;
                    return Ok(false);
                }
                if cx.is_cancelled() {
                    cx.with_original_retirement(|cx|owner.attach_claim(&mut self.claim_slot, minimum, cx))?;
                } else {
                    owner.attach_claim(&mut self.claim_slot, minimum, cx)?;
                }
                return Ok(false);
            }
            if !cx.is_cancelled(){return Ok(false)}
        }
        if self.claim_slot.is_some() || loan.is_some() || download.is_some() || staged.is_some() { return Err(ValueError::invariant("STEP claimed publication has duplicate original owners").into()); }
        if cx.is_cancelled() {
            cx.with_original_retirement(|cx|semio_plugin::app::OriginalDownloadCustody::transfer(joined, output, cx))
        } else {
            semio_plugin::app::OriginalDownloadCustody::transfer(joined, output, cx)
        }
    }
    /// 📬️ Moves the claimed STEP owner into the actual original completion cell.
    pub fn publish_claimed_completion(
        &mut self,
        loan: &mut Option<semio_framework_job::OriginalCallerSourceLoan>,
        download: &mut Option<ArtifactDownloadOutput>,
        staged: &mut Option<semio_plugin::app::OriginalDownloadCustody>,
        joined: &mut Option<semio_plugin::app::OriginalDownloadCustody>,
        ready: &mut Option<semio_plugin::app::OriginalDownloadCustody>,
        completion: &semio_plugin::ArtifactToolCompletion<semio_plugin::EditorApp<crate::Iso16757PlayApp>>,
        published: &mut bool,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if *published { return if ready.is_none(){Ok(true)}else{Err(ValueError::invariant("STEP completion retained its input").into())}; }
        if ready.is_none() {
            self.publish_claimed_custody(loan, download, staged, joined, ready, cx)?;
            return Ok(false);
        }
        completion.complete_claimed_download_original(ready,published,cx)
    }
    /// 📏 Quotes the pending attachment or retirement of a partially admitted claim.
    pub(crate) fn rollback_claim_demand(&self) -> Option<RetirementDemand> {
        type Slot = semio_framework_job::original_return_source::OriginalSourceStockSlot;
        self.claim_slot.as_ref().map(|slot| {
            if slot.has_resident_claim() {
                RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Slot>>(), depth: 1, ..Default::default() }
            } else if slot.terminal_is_empty() {
                RetirementDemand { copy_bytes: std::mem::size_of::<Option<Slot>>(), depth: 1, ..Default::default() }
            } else {
                slot.close_demand()
            }
        })
    }

    /// 🔁️ Returns any in-flight Source claim to its joined download before full rollback.
    pub(crate) fn rollback_claim(&mut self, joined: Option<&mut semio_plugin::app::OriginalDownloadCustody>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        let Some(slot) = self.claim_slot.as_ref() else { return Ok(true); };
        if !slot.has_resident_claim() {
            cx.with_original_retirement(|cx| self.close_empty_claim_slot(cx))?;
            return Ok(false);
        }
        let owner = joined.ok_or_else(|| ValueError::invariant("STEP rollback lost its joined download"))?;
        owner.begin_close();
        let minimum = self.published_release.ok_or_else(|| ValueError::invariant("STEP rollback release liability is missing"))?;
        cx.with_original_retirement(|cx| owner.attach_claim(&mut self.claim_slot, minimum, cx))
    }

    /// 🛑 Begins controlled retirement of every still-owned allocation.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📏 Quotes the next original retirement step.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.claim_birth.terminal_is_empty(){return Ok(self.claim_birth.cancel_demand())}
        if !self.owners.terminal_is_empty(){return self.owners.next_demand(body)}
        if let Some(slot)=self.claim_slot.as_ref(){return if slot.has_resident_claim(){Ok(RetirementDemand{depth:1,..Default::default()})}else if !slot.terminal_is_empty(){Ok(slot.close_demand())}else{Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>>(),depth:1,..Default::default()})}}
        Ok(Default::default())
    }
    /// 🧹 Advances retirement under the same original source and effect.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if !self.claim_birth.terminal_is_empty(){return cx.with_original_retirement(|cx|self.close_claim_birth(cx))}
        if !self.owners.terminal_is_empty(){
            let demand = self.owners.next_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(effect.grant().maximum_copy_bytes, effect))
        }
        if self.claim_slot.is_some(){return cx.with_original_retirement(|cx|self.close_empty_claim_slot(cx))}
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
    /// ✅ Reports when the original output owners are retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.owners.terminal_is_empty() && self.claim_birth.terminal_is_empty() && self.claim_slot.is_none() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
