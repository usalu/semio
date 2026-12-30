//! 🖼️ Original retained JPEG decode and retirement for a pinned page layer.
use semio_framework_pixels::{RasterImage, image_decoding::{ImageDecodeInput, ImageDecodeJob}};
use semio_plugin::__job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::__value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::__value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin::__value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

type Decoder = Option<ImageDecodeJob>;
const PREFIX: &str = "data:image/jpeg;base64,";

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LayerIdentity { pub page: usize, pub object: usize, pub layer: usize }

#[derive(Clone, Copy)]
pub struct WorkDemand { pub retained: RetirementDemand, pub work: u64 }

pub struct JpegExportOwner {
    owner: Option<ControlledRetirement<Decoder>>,
    identity: LayerIdentity,
    source_pointer: usize,
    source_length: usize,
    retiring: bool,
}

fn refusal() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "PDF JPEG export decoder refused") }
fn fits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool {
    grant.maximum_items > 0 && grant.maximum_copy_bytes >= demand.copy_bytes && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_release_bytes >= demand.release_bytes && grant.maximum_depth >= demand.depth
}

impl JpegExportOwner {
    pub fn empty(identity: LayerIdentity) -> Self {
        Self { owner: None, identity, source_pointer: 0, source_length: 0, retiring: false }
    }

    pub fn birth_demand() -> WorkDemand {
        WorkDemand { retained: RetirementDemand { copy_bytes: size_of::<Decoder>(), depth: 1, ..Default::default() }, work: 1 }
    }

    pub fn birth(&mut self, identity: LayerIdentity, data_url: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.owner.is_some() || self.retiring || identity != self.identity || !data_url.starts_with(PREFIX) { return Err(refusal().into()); }
        let demand = Self::birth_demand();
        if cx.is_cancelled() { return Err(refusal().into()); }
        if cx.should_yield() || cx.fuel_remaining() < demand.work || !fits(cx.retained_grant(), demand.retained) { return Ok(false); }
        let owner = ControlledRetirement::new(None::<ImageDecodeJob>).map_err(|_| refusal())?;
        self.owner = Some(owner);
        self.source_pointer = data_url.as_ptr() as usize;
        self.source_length = data_url.len();
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Decoder>(), ..Default::default() };
        cx.consume_fuel(1);
        if let Err(primary) = cx.consume_retained(receipt) {
            return Err(OriginalTurnFailure { effects: receipt, primary: primary.into(), receipt_refusal: None, context_refusal: None, work_refusal: None });
        }
        let job = ImageDecodeJob::new(ImageDecodeInput { mime: "image/jpeg", data: data_url, max_source_bytes: 268439552, max_bytes: 67108864, max_pixels: 2097152, max_chunks: 65536 }).map_err(|_| refusal())?;
        *self.owner.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(refusal)? = Some(job);
        Ok(true)
    }

    fn checked(&self, identity: LayerIdentity, source: &str) -> Result<&ImageDecodeJob, ValueError> {
        if self.retiring || identity != self.identity || source.as_ptr() as usize != self.source_pointer || source.len() != self.source_length { return Err(refusal()); }
        self.owner.as_ref().and_then(ControlledRetirement::original).and_then(Option::as_ref).ok_or_else(refusal)
    }

    pub fn next_work_demand(&self, identity: LayerIdentity, source: &str) -> Result<WorkDemand, ValueError> {
        let job = self.checked(identity, source)?;
        Ok(WorkDemand { retained: RetirementDemand { copy_bytes: job.next_copy_byte_demand().map_err(|_| refusal())?, capacity_bytes: job.next_capacity_byte_demand().map_err(|_| refusal())?, depth: job.next_depth_demand().map_err(|_| refusal())?, ..Default::default() }, work: job.next_work_unit_demand().map_err(|_| refusal())? })
    }

    pub fn advance(&mut self, identity: LayerIdentity, source: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = self.next_work_demand(identity, source)?;
        if cx.is_cancelled() { return Err(refusal().into()); }
        if cx.should_yield() || cx.fuel_remaining() < demand.work || !fits(cx.retained_grant(), demand.retained) { return Ok(false); }
        let next = cx.retained_grant();
        let fuel_items = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX);
        let grant = RetainedCloneGrant {
            maximum_items: next.maximum_items.min(fuel_items),
            maximum_capacity_bytes: demand.retained.capacity_bytes,
            ..next
        };
        let job = self.owner.as_mut().and_then(ControlledRetirement::original_mut).and_then(Option::as_mut).ok_or_else(refusal)?;
        let mut observed = None;
        let mut invoked = false;
        let turn = cx.with_original_effect(grant, |_, effect| {
            invoked = true;
            let result = job.advance(source, effect);
            observed = Some(effect.performed_work());
            result
        });
        let (result, performed) = match turn {
            Ok(Some(value)) => value,
            Ok(None) => return Ok(false),
            Err(primary) => {
                let receipt = if invoked { job.last_turn_progress() } else { Default::default() };
                cx.consume_fuel(u64::try_from(observed.unwrap_or(0)).unwrap_or(u64::MAX));
                let receipt_refusal = cx.consume_retained(receipt).err();
                return Err(OriginalTurnFailure { effects: receipt, primary: primary.into(), receipt_refusal, context_refusal: None, work_refusal: None });
            }
        };
        let receipt = match &result { Ok((_, receipt)) => *receipt, Err(_) => job.last_turn_progress() };
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        let receipt_refusal = cx.consume_retained(receipt).err();
        match (result, receipt_refusal) {
            (Ok((progress, _)), None) => Ok(progress.done),
            (result, receipt_refusal) => {
                let primary = if result.is_err() { refusal() } else { receipt_refusal.clone().unwrap_or_else(refusal) };
                Err(OriginalTurnFailure { effects: receipt, primary: primary.into(), receipt_refusal: if result.is_err() { receipt_refusal } else { None }, context_refusal: None, work_refusal: None })
            }
        }
    }

    pub fn result(&self, identity: LayerIdentity, source: &str) -> Result<&RasterImage, ValueError> {
        self.checked(identity, source)?.result().map_err(|_| refusal())
    }

    pub fn begin_retirement(&mut self) { self.retiring = true; }

    pub fn retirement_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.owner.as_ref().map_or(Ok(Default::default()), |owner| owner.next_demand(body))
    }

    pub fn retire_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.retiring { return Err(refusal().into()); }
        let Some(owner) = self.owner.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = owner.next_demand(body)?;
        close_original_effect_step(cx, demand, |effect| owner.step(body, effect))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.retiring && self.owner.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
    }
}
