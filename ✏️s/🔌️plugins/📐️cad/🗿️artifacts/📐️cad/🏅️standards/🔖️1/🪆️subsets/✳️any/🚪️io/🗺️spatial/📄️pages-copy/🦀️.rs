//! 📄️ Exact bounded transfer of original pages into a contiguous archive field.
use semio_framework_job::{close_original_retained_step, OriginalContiguousJobBytes, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::NativeAllocationIdentity};
use semio_os_kernel::os_store::owned_schema_decode::{OwnedSchemaDecodePages, OWNED_SCHEMA_DECODE_PAGE_BYTES};

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

/// 📖️ Borrows fixed original byte fragments from a completed paged owner.
pub trait SpatialPageSource {
    fn identity(&self) -> (usize, usize);
    fn is_ready(&self) -> bool;
    fn fragment(&self, offset: usize) -> Option<&[u8]>;
}

impl SpatialPageSource for OwnedSchemaDecodePages {
    fn identity(&self) -> (usize, usize) { (self.slot_address(), self.byte_count()) }
    fn is_ready(&self) -> bool { self.is_sealed() }
    fn fragment(&self, offset: usize) -> Option<&[u8]> {
        let page = self.admitted_page(offset / OWNED_SCHEMA_DECODE_PAGE_BYTES)?.as_slice();
        page.get(offset % OWNED_SCHEMA_DECODE_PAGE_BYTES..)
    }
}

impl<const N: usize> SpatialPageSource for semio_framework_value::paged::PagedBytes<N> {
    fn identity(&self) -> (usize, usize) { (std::ptr::from_ref(self) as usize, self.len()) }
    fn is_ready(&self) -> bool { true }
    fn fragment(&self, offset: usize) -> Option<&[u8]> { self.contiguous_at(offset) }
}

/// 🧳️ Keeps the original page identity and one settled contiguous backing through transfer or close.
pub struct SpatialPagedVecPreparation {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    pages: (usize, usize),
    copier: Option<OriginalContiguousJobBytes>,
    born: bool,
    chunk: Option<(usize, usize)>,
    output_identity: Option<(usize, usize)>,
    done: bool,
}

impl SpatialPagedVecPreparation {
    /// 🪫️ Reports whether the original copier has returned all owned backing.
    pub fn terminal_is_empty(&self) -> bool { self.copier.is_none() }
    /// 🌱️ Binds sealed original pages without retaining sibling borrows.
    pub fn new<S: SpatialPageSource + ?Sized>(pages: &S, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        if !pages.is_ready() || pages.identity().1 == 0 { return Err(invalid("spatial page copy requires nonempty sealed original pages").into()); }
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial page copy requires its original decoder"))?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, pages: pages.identity(), copier: None, born: false, chunk: None, output_identity: None, done: false })
    }

    /// ⏯️ Selects and settles one bounded page prefix, then moves the exact contiguous backing.
    pub fn advance<S: SpatialPageSource + ?Sized>(&mut self, pages: &S, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) || self.pages != pages.identity() || !pages.is_ready() { return Err(invalid("spatial page copy changed its original source or decoder").into()); }
        if self.done {
            if output.as_ref().map(|bytes| (bytes.as_ptr() as usize, bytes.len())) != self.output_identity { return Err(invalid("spatial page output changed after transfer").into()); }
            return Ok(true);
        }
        if !self.born {
            if output.is_some() { return Err(invalid("spatial page copy destination is occupied").into()); }
            if !OriginalContiguousJobBytes::admit(self.pages.1, &mut self.copier, cx)? { return Ok(false); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.born = true; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        let copier = self.copier.as_mut().expect("admitted spatial page copier");
        if output.is_some() {
            if !copier.terminal_is_empty() || output.as_ref().map(|bytes| (bytes.as_ptr() as usize, bytes.len())) != self.output_identity { return Err(invalid("spatial page output changed or appeared before its original source closed").into()); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalContiguousJobBytes>>() + 1, depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.copier = None; self.done = true; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
            return Ok(self.done);
        }
        if let Some((start, length)) = self.chunk {
            let current = copier.retained_length();
            if current == start + length {
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<(usize, usize)>>(), ..Default::default() };
                if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
                self.chunk = None; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
            }
            if current != start { return Err(invalid("spatial page copy changed its pending prefix").into()); }
            let page = pages.fragment(start).ok_or_else(|| invalid("spatial page copy lost its original page"))?;
            if page.len() < length { return Err(invalid("spatial page copy changed its original fragment").into()); }
            copier.append(&page[..length], cx)?; return Ok(false);
        }
        if copier.taking() { copier.take_into(output, cx)?; return Ok(false); }
        if !copier.complete() {
            let offset = copier.retained_length();
            let page = pages.fragment(offset).ok_or_else(|| invalid("spatial page copy lost its original page"))?;
            let length = page.len().min(cx.retained_grant().maximum_copy_bytes);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<(usize, usize)>>(), ..Default::default() };
            if length == 0 || cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.chunk = Some((offset, length)); cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        if self.output_identity.is_none() {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<(usize, usize)>>(), ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            let bytes = copier.borrowed_bytes().ok_or_else(|| invalid("spatial page copy lost its completed backing"))?;
            self.output_identity = Some((bytes.as_ptr() as usize, bytes.len())); cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        copier.take_into(output, cx)?; Ok(false)
    }

    /// 📏️ Quotes the next actual original backing or metadata close.
    pub fn close_demands(&self) -> RetirementDemand {
        match self.copier.as_ref() {
            Some(copier) if !copier.terminal_is_empty() => copier.retirement_demands(),
            Some(_) => RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalContiguousJobBytes>>(), depth: 1, ..Default::default() },
            None => Default::default(),
        }
    }

    /// ♻️ Returns a partial contiguous backing to its genuine original source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) { return Err(invalid("spatial page close changed its original source or decoder").into()); }
        if let Some(copier) = self.copier.as_mut() { if !copier.terminal_is_empty() { copier.retire_step(cx)?; return Ok(false); } }
        if self.copier.is_some() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalContiguousJobBytes>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.copier = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?; return Ok(false);
        }
        Ok(true)
    }
}

impl Drop for SpatialPagedVecPreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.copier.as_ref().is_none_or(OriginalContiguousJobBytes::terminal_is_empty), "spatial page copy requires funded close"); }
}
