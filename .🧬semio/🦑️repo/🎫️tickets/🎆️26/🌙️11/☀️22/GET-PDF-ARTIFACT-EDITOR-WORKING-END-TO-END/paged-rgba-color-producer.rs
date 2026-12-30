//! 🧪 Ticket-local paged color producer; production integration and real Source accounting remain unverified.
use semio_framework_pixels::{PagedRaster, png_encoding::PagedPngRasterSource};
use semio_framework_value::{PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_plugin::__job::{close_original_effect_step, close_original_quoted_retained_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use std::mem::size_of;

pub struct OwnedPagedRgba(pub PagedRaster);
impl RetireOwned for OwnedPagedRgba {
    type RetirementCursor = <PagedRaster as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.0.retirement_seed() }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.0.retirement_birth_bytes() }
    fn controlled_retirement_supported() -> bool { PagedRaster::controlled_retirement_supported() }
}
impl PagedPngRasterSource for OwnedPagedRgba {
    fn width(&self) -> u32 { self.0.width }
    fn height(&self) -> u32 { self.0.height }
    fn byte_len(&self) -> usize { self.0.samples.len().saturating_mul(4) }
    fn byte_at(&self, index: usize) -> Option<u8> { self.0.samples.get(index / 4).map(|p| p[index % 4]) }
    fn byte_depth(&self, index: usize) -> Result<usize, ValueError> { self.0.samples.next_get_depth_demand(index / 4).map_err(Into::into) }
}

#[derive(Clone, Copy)] pub struct Quote { pub retained: RetirementDemand, pub work: u64 }
pub enum FailureKind { Value(ValueError), Reservation(PagedListReservationFailure) }
pub struct Failure { pub kind: FailureKind, pub effects: RetainedCloneProgress }
impl From<ValueError> for Failure { fn from(value: ValueError) -> Self { Self { kind: FailureKind::Value(value), effects: Default::default() } } }
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "PDF paged color state is invalid") }
fn work_refused() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "PDF paged color work refused") }

pub struct PagedColorFinish {
    source_pointer: usize,
    source_length: usize,
    revision: [u8; 32],
    width: u32,
    height: u32,
    border: Option<[f64; 3]>,
    step: f64,
    pending: Option<[u8; 4]>,
    owner: ControlledRetirement<Option<PagedRaster>>,
    closing: bool,
    transferred: bool,
}
impl PagedColorFinish {
    pub fn birth_quote() -> Quote { Quote { retained: RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }, work: 1 } }
    pub fn birth(output: &mut Option<Self>, input: &[[f64; 3]], revision: [u8; 32], width: u32, height: u32, border: Option<[f64; 3]>, step: f64, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if cancelled || output.is_some() || width == 0 || height == 0 || !step.is_finite() || step <= 0.0 || (width as usize).checked_mul(height as usize) != Some(input.len()) { return Err(invalid()); }
        let quote = Self::birth_quote();
        if !effect.funds(quote.retained, quote.work)? { return Ok(None); }
        if !effect.performed(quote.work)? { return Err(work_refused()); }
        let raster = PagedRaster { width, height, ..Default::default() };
        let owner = ControlledRetirement::new(Some(raster)).map_err(|(error, _)| error)?;
        *output = Some(Self { source_pointer: input.as_ptr() as usize, source_length: input.len(), revision, width, height, border, step, pending: None, owner, closing: false, transferred: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.retained.copy_bytes, ..Default::default() }))
    }
    fn check(&self, input: &[[f64; 3]], revision: [u8; 32]) -> Result<(), ValueError> {
        if self.closing || self.transferred || self.revision != revision || self.source_pointer != input.as_ptr() as usize || self.source_length != input.len() { return Err(invalid()); }
        Ok(())
    }
    fn raster(&self) -> Result<&PagedRaster, ValueError> { self.owner.original().and_then(Option::as_ref).ok_or_else(invalid) }
    pub fn is_complete(&self) -> bool { !self.transferred && self.pending.is_none() && self.raster().is_ok_and(|r| r.samples.len() == self.source_length) }
    pub fn quote(&self, input: &[[f64; 3]], revision: [u8; 32]) -> Result<Option<Quote>, ValueError> {
        self.check(input, revision)?;
        let samples = &self.raster()?.samples;
        if self.is_complete() { return Ok(None); }
        if !samples.has_reserved_slot() {
            return Ok(Some(Quote { retained: RetirementDemand { copy_bytes: samples.next_reserve_copy_byte_demand()?, capacity_bytes: samples.next_allocation_bytes()?, depth: samples.next_reserve_depth_demand()?, ..Default::default() }, work: samples.reserve_one_work_demand()? }));
        }
        if self.pending.is_some() { return Ok(Some(Quote { retained: samples.push_reserved_source_demand()?, work: samples.push_reserved_source_work_demand()? })); }
        Ok(Some(Quote { retained: RetirementDemand { copy_bytes: size_of::<Option<[u8;4]>>(), depth: 1, ..Default::default() }, work: 4 }))
    }
    pub fn advance(&mut self, input: &[[f64; 3]], revision: [u8; 32], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, Failure> {
        let before = effect.performed_work();
        let result = self.advance_inner(input, revision, cancelled, effect);
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
    fn advance_inner(&mut self, input: &[[f64; 3]], revision: [u8; 32], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, Failure> {
        if cancelled { return Err(invalid().into()); }
        let Some(quote) = self.quote(input, revision)? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !effect.funds(quote.retained, quote.work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let raster = self.owner.original_mut().and_then(Option::as_mut).ok_or_else(invalid)?;
        if !raster.samples.has_reserved_slot() {
            let turn = raster.samples.reserve_one_funded(effect);
            return match turn.result {
                Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(Default::default())),
                Ok(PagedListReservationOutcome::Ready(progress)) => Ok(RetainedCloneStep::Progress(progress)),
                Err(error) => {
                    let effects = match &error { PagedListReservationFailure::Allocation { error, copied_bytes } => RetainedCloneProgress { copied_items: usize::from(*copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes: *copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() }, PagedListReservationFailure::Work(_) => Default::default() };
                    Err(Failure { kind: FailureKind::Reservation(error), effects })
                }
            };
        }
        if self.pending.is_some() {
            return raster.samples.push_reserved_effect(&mut self.pending, effect).result.map_err(Into::into);
        }
        if !effect.performed(quote.work)? { return Err(work_refused().into()); }
        let index = raster.samples.len();
        let pixel = *input.get(index).ok_or_else(invalid)?;
        let (column, row) = (index % self.width as usize, index / self.width as usize);
        let framed = column == 0 || row == 0 || column + 1 == self.width as usize || row + 1 == self.height as usize;
        let [r, g, b] = self.border.filter(|_| framed).unwrap_or(pixel).map(|value| ((value * 255.0 / self.step).round() * self.step).clamp(0.0, 255.0) as u8);
        self.pending = Some([r, g, b, 255]);
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.retained.copy_bytes, ..Default::default() }))
    }
    pub fn handoff_quote() -> Quote { Quote { retained: RetirementDemand { copy_bytes: size_of::<Option<PagedRaster>>() + size_of::<Option<OwnedPagedRgba>>() + size_of::<bool>(), depth: 1, ..Default::default() }, work: 1 } }
    pub fn handoff(&mut self, output: &mut Option<OwnedPagedRgba>, input: &[[f64; 3]], revision: [u8; 32], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.check(input, revision)?;
        if cancelled || !self.is_complete() || output.is_some() { return Err(invalid()); }
        let quote = Self::handoff_quote();
        if !effect.funds(quote.retained, quote.work)? { return Ok(None); }
        if !effect.performed(quote.work)? { return Err(work_refused()); }
        let raster = self.owner.original_mut().and_then(Option::take).ok_or_else(invalid)?;
        *output = Some(OwnedPagedRgba(raster));
        self.transferred = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.retained.copy_bytes, ..Default::default() }))
    }
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.pending.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<[u8;4]>>(), depth: 1, ..Default::default() }); }
        self.owner.next_demand(body)
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Err(invalid().into()); }
        if self.pending.is_some() {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return close_original_quoted_retained_step(cx, demand, 1, |_| {
                self.pending.take();
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if self.owner.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.owner.next_demand(body)?;
        close_original_effect_step(cx, demand, |effect| self.owner.step(body, effect))
    }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.pending.is_none() && self.owner.terminal_is_empty() }
}
