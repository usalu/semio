//! 📤️ Original Source handoff from a pinned stored ZIP producer to a segmented queue.
use semio_plugin::__job::{close_original_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_plugin::__value::{RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use std::mem::size_of;

#[derive(Default,semio_plugin::__value::RetireOwned)]
struct Owners { queue: Option<ArtifactOutputChunks>, donor: Option<Vec<u8>> }

/// 🧷️ Holds the exact source's output queue and at most one original donor.
pub struct ZipOriginalQueue {
    owners: ControlledRetirement<Owners>,
    binding: OriginalSourceBinding,
    zip_address: Option<usize>,
    closing: bool,
}

/// 🏷️ Caller-owned ZIP metadata admitted before terminal transfer.
#[derive(semio_plugin::__value::RetireOwned)]
pub struct ZipDownloadMetadata { pub filename: String, pub mime_type: String, pub encoding: String }

fn invariant(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn donor_eligible(length: usize, capacity: usize, page_limit: usize, queued: usize, maximum: usize, produced: usize, complete: bool) -> bool {
    if length == 0 || length > page_limit || capacity > page_limit || capacity < length { return false; }
    let Some(end) = queued.checked_add(length) else { return false; };
    end <= maximum && end <= produced && (length == page_limit || complete && end == produced)
}

fn seal_eligible(queued: usize, produced: usize, complete: bool, donor_pending: bool) -> bool {
    complete && !donor_pending && queued > 0 && queued == produced
}


impl ZipOriginalQueue {
    /// 🌱️ Admits the empty bridge and its original Source binding before acquiring custody.
    pub fn admit(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if let Some(owner) = output.as_ref() { owner.same_source(cx)?; return Ok(true); }
        if cx.is_cancelled() { return Ok(false); }
        let copy = 2 * size_of::<Option<Self>>();
        if !cx.charge_retained_item(copy, 0, 0)? { return Ok(false); }
        *output = Some(Self { owners: ControlledRetirement::retain(Owners::default()), binding: OriginalSourceBinding::borrow(cx), zip_address: None, closing: false });
        Ok(true)
    }
    fn same_source(&self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?;
        if !self.binding.matches(cx) { return Err(invariant("ZIP queue requires its original Source").into()); }
        Ok(())
    }

    fn same_zip(&self, zip: &StoredZipStream) -> Result<(), ValueError> {
        if self.zip_address != Some(std::ptr::from_ref(zip) as usize) { return Err(invariant("ZIP queue requires the pinned original ZIP writer")); }
        Ok(())
    }

    /// 📥️ Receives the original empty queue and pins the supplied ZIP writer identity.
    pub fn receive(&mut self, queue: &mut Option<ArtifactOutputChunks>, zip: &StoredZipStream, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.same_source(cx)?;
        if self.zip_address.is_some() {
            self.same_zip(zip)?;
            let held = self.owners.original().and_then(|owners| owners.queue.as_ref()).is_some();
            return if queue.is_none() && held { Ok(true) } else { Err(invariant("ZIP queue recipient changed").into()) };
        }
        if self.closing || cx.is_cancelled() { return Ok(false); }
        let source = queue.as_ref().ok_or_else(|| invariant("original ZIP output queue is absent"))?;
        if source.is_sealed() || source.bytes() != 0 || zip.position() != 0 || zip.phase() != Ok(ZipPhase::BetweenEntries) {
            return Err(invariant("ZIP output and producer must begin empty").into());
        }
        if self.owners.original().is_none() { return Err(invariant("ZIP queue is retiring").into()); }
        let copy = size_of::<Option<ArtifactOutputChunks>>() * 2 + size_of::<Option<usize>>();
        if !cx.charge_retained_item(copy, 0, 0)? { return Ok(false); }
        let owners = self.owners.original_mut().expect("validated ZIP owner");
        owners.queue = queue.take();
        self.zip_address = Some(std::ptr::from_ref(zip) as usize);
        Ok(true)
    }

    /// 📏️ Quotes the real next queue push, including any slot-table allocation.
    pub fn push_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let owners = self.owners.original().ok_or_else(|| invariant("ZIP queue is retiring"))?;
        if owners.donor.is_none() { return Ok(None); }
        let queue = owners.queue.as_ref().ok_or_else(|| invariant("ZIP queue is absent"))?;
        Ok(queue.next_original_push_demands())
    }

    /// 📨️ Takes an already funded original full donor, or the final short donor, without copying its payload.
    pub fn offer(&mut self, donor: &mut Option<Vec<u8>>, zip: &StoredZipStream, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.same_source(cx)?;
        self.same_zip(zip)?;
        if self.closing || cx.is_cancelled() { return Ok(false); }
        let owners = self.owners.original().ok_or_else(|| invariant("ZIP queue is retiring"))?;
        if owners.donor.is_some() { return Ok(false); }
        let queue = owners.queue.as_ref().ok_or_else(|| invariant("ZIP queue is absent"))?;
        let page = donor.as_ref().ok_or_else(|| invariant("ZIP donor is absent"))?;
        let phase = zip.phase().map_err(|_| invariant("ZIP writer did not finish normally"))?;
        if !donor_eligible(page.len(), page.capacity(), ArtifactOutputChunks::CHUNK_BYTES, queue.bytes(), queue.maximum(), zip.position() as usize, phase == ZipPhase::Complete) {
            return Err(invariant("ZIP donor does not fit its original producer frontier").into());
        }
        let copy = 2 * size_of::<Option<Vec<u8>>>();
        if !cx.charge_retained_item(copy, 0, 0)? { return Ok(false); }
        self.owners.original_mut().expect("validated ZIP owner").donor = donor.take();
        Ok(true)
    }

    /// 🚚️ Retries the same donor after a denied grant or a separately funded queue slot allocation.
    pub fn push(&mut self, zip: &StoredZipStream, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.same_source(cx)?;
        self.same_zip(zip)?;
        if self.closing || cx.is_cancelled() { return Ok(false); }
        let owners = self.owners.original_mut().ok_or_else(|| invariant("ZIP queue is retiring"))?;
        let queue = owners.queue.as_ref().ok_or_else(|| invariant("ZIP queue is absent"))?;
        if owners.donor.is_none() { return Err(invariant("ZIP donor is absent").into()); }
        queue.push_original(&mut owners.donor, None, cx)
    }

    /// 🔏️ Seals only when every byte generated by the completed pinned ZIP has reached the queue.
    pub fn seal(&mut self, zip: &StoredZipStream, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.same_source(cx)?;
        self.same_zip(zip)?;
        if self.closing || cx.is_cancelled() { return Ok(false); }
        let owners = self.owners.original().ok_or_else(|| invariant("ZIP queue is retiring"))?;
        let queue = owners.queue.as_ref().ok_or_else(|| invariant("ZIP queue is absent"))?;
        if !seal_eligible(queue.bytes(), zip.position() as usize, zip.phase() == Ok(ZipPhase::Complete), owners.donor.is_some()) { return Ok(false); }
        if queue.is_sealed() { return Ok(true); }
        queue.seal_original(cx)
    }

    /// 🎁️ Moves the sealed original queue and admitted metadata directly into the real download recipient.
    pub fn finish_into(&mut self, metadata: &mut Option<ZipDownloadMetadata>, output: &mut Option<ArtifactDownloadOutput>, zip: &StoredZipStream, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.same_source(cx)?;
        self.same_zip(zip)?;
        if output.is_some() { return Err(invariant("ZIP download recipient is occupied").into()); }
        if self.closing || cx.is_cancelled() { return Ok(false); }
        let meta = metadata.as_ref().ok_or_else(|| invariant("ZIP download metadata is absent"))?;
        if meta.filename.len() > 4096 || meta.filename.capacity() > 4096 || meta.mime_type != "application/zip" || meta.mime_type.capacity() > 4096 || meta.encoding != "identity" || meta.encoding.capacity() > 4096 { return Err(invariant("ZIP download metadata is invalid").into()); }
        let owners = self.owners.original().ok_or_else(|| invariant("ZIP queue is retiring"))?;
        let queue = owners.queue.as_ref().ok_or_else(|| invariant("ZIP queue was already transferred"))?;
        if owners.donor.is_some() || !queue.is_sealed() || queue.bytes() != zip.position() as usize || zip.phase() != Ok(ZipPhase::Complete) { return Err(invariant("ZIP output frontier changed").into()); }
        let copy = size_of::<Option<ArtifactOutputChunks>>() + size_of::<Option<ZipDownloadMetadata>>() + size_of::<Option<ArtifactDownloadOutput>>() + size_of::<ArtifactDownloadOutput>();
        if !cx.charge_retained_item(copy, 0, 0)? { return Ok(false); }
        let queue = self.owners.original_mut().expect("validated ZIP owner").queue.take().expect("validated ZIP queue");
        let meta = metadata.take().expect("validated ZIP metadata");
        *output = Some(ArtifactDownloadOutput { notice: None, filename: meta.filename, mime_type: meta.mime_type, encoding: Some(meta.encoding), chunks: queue, media_export_handle: None, media_export_metadata: None });
        Ok(true)
    }

    /// 🛑️ Keeps queue and donor under their original owner for paid close.
    pub fn begin_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.same_source(cx)?;
        if self.closing { return Ok(true); }
        if !cx.charge_retirement_retained_item(size_of::<bool>(), 0, 0)? { return Ok(false); }
        self.closing = true;
        Ok(true)
    }
    /// 📏️ Quotes the next real owner retirement action.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.owners.next_demand(body) }
    /// ♻️ Returns one bounded close step under the original retirement context.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.same_source(cx)?;
        if !self.closing { return Err(invariant("ZIP queue close has not begun").into()); }
        if self.owners.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.owners.next_demand(body)?;
        close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
    }
    /// 🟢️ Reports whether all queue and donor custody was returned.
    pub fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}
