//! 🥞️ Retained RGB PSD and PSB composite ingress.
use super::*;
use semio_s_artifact_stdio_psd::{PsdError, PsdHeader, PsdLimits, PsdOwnedAdmission, PsdRawImage, PsdRawOwnedJob, PsdRleOwnedJob, PsdZipOwnedJob};

#[derive(Default)]
pub(super) struct PsdIngress {
    selected: bool, source_ready: bool, job_ready: bool, phase: u8, compression: Option<u16>,
    source: Option<PsdOwnedAdmission>, job: Option<PsdRawOwnedJob>, rle: Option<PsdRleOwnedJob>, zip: Option<PsdZipOwnedJob>,
    pub(super) header: Option<PsdHeader>, pub(super) result: Option<PsdRawImage>,
    retirement: RetainedCloneClose,
}
impl PsdIngress {
    pub(super) fn selected(&self) -> bool { self.selected }
    pub(super) fn ready(&self) -> bool { self.result.is_some() }
    pub(super) fn empty(&self) -> bool { self.source.is_none() && self.job.is_none() && self.rle.is_none() && self.zip.is_none() && self.result.is_none() && self.retirement.is_empty() }
    fn error(error: PsdError) -> PngDecodeError {
        match error {
            PsdError::Cancelled => PngDecodeError::Cancelled,
            PsdError::Limit { .. } => PngDecodeError::Invalid("PSD exceeds its import limit"),
            PsdError::UnsupportedCompression(_) => PngDecodeError::Invalid("PSD compression is unsupported"),
            PsdError::UnsupportedColorMode(_) | PsdError::UnsupportedDepth(_) | PsdError::UnsupportedVersion(_) | PsdError::Malformed("the raw RGB8 composite subset") | PsdError::Malformed("the RLE RGB8 composite subset") | PsdError::Malformed("the ZIP RGB8 composite subset") => PngDecodeError::Invalid("PSD format is unsupported"),
            _ => PngDecodeError::Invalid("PSD data is malformed or truncated"),
        }
    }
    pub(super) fn step(&mut self, bytes: &mut Option<Vec<u8>>, construction: &mut OriginalConstructionAdmission, failure: &mut Option<PngDecodeError>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(png_refusal(&PngDecodeError::Cancelled).into()) }
        if self.ready() { return Ok(true) }
        if !self.source_ready {
            let copy = size_of::<PsdOwnedAdmission>() + size_of::<Option<Vec<u8>>>() + size_of::<Option<PsdHeader>>() + size_of::<bool>();
            let selected = &mut self.selected; let header = &mut self.header; let source = &mut self.source;
            let ready = admit_original_construction_settled(cx, construction, source, OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 }, 1, |_, _| {
                *selected = true;
                let data = bytes.take().unwrap();
                let limits = PsdLimits { maximum_file_bytes: MAXIMUM_ENCODED_BYTES, maximum_dimension: 300_000, maximum_decoded_bytes: (MAX_IMAGE_PIXELS as u64) * 4, composite_only: true, ..PsdLimits::default() };
                let result = match PsdOwnedAdmission::new(data, limits) {
                    Ok(source) => { *header = Some(source.header()); Ok((source, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })) },
                    Err(refused) => { *bytes = Some(refused.bytes); let error = Self::error(refused.error); let primary = png_refusal(&error); *failure = Some(error); Err(primary.with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Vec<u8>>>(), ..Default::default() })) },
                };
                RetainedWorkOutcome { result, work: 1 }
            })?;
            self.source_ready = ready; return Ok(false)
        }
        if self.phase < 6 {
            let grant = cx.retained_grant();
            let demand = RetirementDemand { copy_bytes: size_of::<PsdOwnedAdmission>() + size_of::<Option<u16>>(), depth: 1, ..Default::default() };
            if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || cx.fuel_remaining() == 0 || cx.should_yield() { return Ok(false) }
            let phase = self.phase; let next_phase = &mut self.phase; let compression = &mut self.compression; let source = self.source.as_mut().ok_or_else(|| ValueError::invariant("PSD source is absent"))?;
            let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                if effect.remaining_work_units().unwrap_or(0) == 0 || !effect.performed(1).map_err(|_| PsdError::Malformed("PSD source work"))? { return Ok((false, RetainedCloneProgress::default())) }
                let done = match phase {
                    0..=3 => { let turn = source.advance(1).map_err(|error| error.error)?; if phase == 3 { let span = turn.section.ok_or(PsdError::Malformed("the composite image"))?; let prefix = source.bytes().get(span.start..span.start.saturating_add(2)).filter(|_| span.end - span.start >= 2).ok_or(PsdError::Truncated("the composite image"))?; *compression = Some(u16::from_be_bytes([prefix[0], prefix[1]])); } true },
                    4 => source.advance_resource(1).map_err(|error| error.error)?.done,
                    _ => match *compression { Some(0) => { source.begin_raw_composite(1).map_err(|error| error.error)?; true }, Some(1 | 2 | 3) => true, Some(code) => return Err(PsdError::UnsupportedCompression(code)), None => return Err(PsdError::Malformed("the composite image")) },
                };
                if done { *next_phase += 1; }
                Ok((done, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            })? else { return Ok(false) };
            cx.consume_work(performed);
            let (_done, receipt) = match result { Ok(value) => value, Err(error) => { if performed != 0 { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; } let error = Self::error(error); let primary = png_refusal(&error); *failure = Some(error); return Err(primary.into()) } };
            cx.consume_retained(receipt)?; return Ok(false)
        }
        if !self.job_ready {
            let is_rle = self.compression == Some(1); let is_zip = matches!(self.compression, Some(2 | 3));
            let copy = size_of::<PsdOwnedAdmission>() + if is_rle { size_of::<PsdRleOwnedJob>() } else if is_zip { size_of::<PsdZipOwnedJob>() } else { size_of::<PsdRawOwnedJob>() };
            let source = &mut self.source;
            let ready = if is_rle {
                admit_original_construction_settled(cx, construction, &mut self.rle, OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 }, 1, |_, _| {
                    let owned = source.take().unwrap();
                    let result = match PsdRleOwnedJob::new(owned) { Ok(job) => Ok((job, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })), Err((error, owned)) => { *source = Some(owned); let error = Self::error(error); let primary = png_refusal(&error); *failure = Some(error); Err(primary.with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<PsdOwnedAdmission>(), ..Default::default() })) } };
                    RetainedWorkOutcome { result, work: 1 }
                })?
            } else if is_zip {
                admit_original_construction_settled(cx, construction, &mut self.zip, OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 }, 1, |_, _| {
                    let owned = source.take().unwrap();
                    let result = match PsdZipOwnedJob::new(owned) { Ok(job) => Ok((job, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })), Err((error, owned)) => { *source = Some(owned); let error = Self::error(error); let primary = png_refusal(&error); *failure = Some(error); Err(primary.with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<PsdOwnedAdmission>(), ..Default::default() })) } };
                    RetainedWorkOutcome { result, work: 1 }
                })?
            } else {
                admit_original_construction_settled(cx, construction, &mut self.job, OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 }, 1, |_, _| {
                    let owned = source.take().unwrap();
                    let result = match PsdRawOwnedJob::new(owned) { Ok(job) => Ok((job, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })), Err(owned) => { *source = Some(owned); Err(ValueError::invariant("PSD raw source was not admitted").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<PsdOwnedAdmission>(), ..Default::default() })) } };
                    RetainedWorkOutcome { result, work: 1 }
                })?
            };
            self.job_ready = ready; return Ok(false)
        }
        let (done, demand) = match (&self.job, &self.rle, &self.zip) {
            (Some(job), None, None) => (job.progress().done, job.next_demand()),
            (None, Some(job), None) => (job.progress().done, job.next_demand()),
            (None, None, Some(job)) => (job.progress().done, job.next_demand()),
            _ => return Err(ValueError::invariant("PSD job is absent or ambiguous").into()),
        };
        let demand = if done { RetirementDemand { copy_bytes: size_of::<PsdRawImage>() + size_of::<Option<PsdRawImage>>(), depth: 1, ..Default::default() } } else { demand };
        let ceiling = cx.original_turn_ceiling().0;
        if demand.capacity_bytes > ceiling.maximum_capacity_bytes || demand.copy_bytes > ceiling.maximum_copy_bytes || demand.depth > ceiling.maximum_depth || ceiling.maximum_items == 0 { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "PSD decode demand exceeds the capacity of any turn").into()) }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || cx.fuel_remaining() == 0 || cx.should_yield() { return Ok(false) }
        let cancel = cx.borrowed_original_cancel_token()?; let now = cx.clock_source(); let deadline = cx.deadline_us();
        let raw = &mut self.job; let rle = &mut self.rle; let zip = &mut self.zip;
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            match (raw, rle, zip) {
                (Some(job), None, None) => if done { job.take_result(effect).map(|result| (result, RetainedCloneProgress::default())).map_err(|error| (error, RetainedCloneProgress::default())) } else { job.advance(effect).map(|(_, receipt)| (None, receipt)).map_err(|error| (error, job.last_turn_progress())) },
                (None, Some(job), None) => if done { job.take_result(effect).map(|result| (result, RetainedCloneProgress::default())).map_err(|error| (error, RetainedCloneProgress::default())) } else { job.advance(effect).map(|(_, receipt)| (None, receipt)).map_err(|error| (error, job.last_turn_progress())) },
                (None, None, Some(job)) => if done { job.take_result(effect).map(|result| (result, RetainedCloneProgress::default())).map_err(|error| (error, RetainedCloneProgress::default())) } else { job.advance_while(effect, &mut || !cancel.is_cancelled_now() && now().is_some_and(|instant| instant < deadline)).map(|(_, receipt)| (None, receipt)).map_err(|error| (error, job.last_turn_progress())) },
                _ => Err((PsdError::Malformed("the PSD job owner"), RetainedCloneProgress::default())),
            }
        })? else { return Ok(false) };
        cx.consume_work(performed);
        match result {
            Ok((Some((image, mut receipt)), _)) => { receipt.copied_bytes += size_of::<Option<PsdRawImage>>(); self.result = Some(image); cx.consume_retained(receipt)?; },
            Ok((None, receipt)) => cx.consume_retained(receipt)?,
            Err((error, receipt)) => { cx.consume_retained(receipt)?; let error = Self::error(error); let primary = png_refusal(&error); *failure = Some(error); return Err(primary.into()) },
        }
        Ok(self.ready())
    }
    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.retirement.is_empty() { return self.retirement.demands(body) }
        if self.source.is_some() { return self.retirement.next_owner_demands::<PsdOwnedAdmission>(true, &None, body) }
        if self.job.is_some() { return self.retirement.next_owner_demands::<PsdRawOwnedJob>(true, &None, body) }
        if self.rle.is_some() { return self.retirement.next_owner_demands::<PsdRleOwnedJob>(true, &None, body) }
        if self.zip.is_some() { return self.retirement.next_owner_demands::<PsdZipOwnedJob>(true, &None, body) }
        if self.result.is_some() { return self.retirement.next_owner_demands::<PsdRawImage>(true, &None, body) }
        Ok(Default::default())
    }
    pub(super) fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect) }
        let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { return Ok(self.retirement.begin_granted(&mut self.$field, effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))) } }; }
            retire!(source); retire!(job); retire!(rle); retire!(zip); retire!(result); Ok(RetainedCloneStep::Complete(Default::default()))
        })();
        RetirementPollExit::settle(effect, result)
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
