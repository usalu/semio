//! 🎟️ Bounded original-source window whose bytes are read only after their lookup work is paid.


use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;

const MAXIMUM_SPAN_COPY_BYTES: u64 = 128;

pub trait JsonReadSource {
    fn byte_len(&self)->usize;
    fn byte_at(&self,index:usize)->Option<u8>;
    fn byte_work_demand(&self, _index: usize) -> Result<u64, ValueError> { Ok(1) }
    fn byte_span_at(&self, _index: usize) -> Option<&[u8]> { None }
    fn byte_span_work_demand(&self, _index: usize) -> Result<Option<u64>, ValueError> { Ok(None) }
}
impl<S: JsonReadSource + ?Sized> JsonReadSource for &S {
    fn byte_len(&self) -> usize { (**self).byte_len() }
    fn byte_at(&self, index: usize) -> Option<u8> { (**self).byte_at(index) }
    fn byte_work_demand(&self, index: usize) -> Result<u64, ValueError> { (**self).byte_work_demand(index) }
    fn byte_span_at(&self, index: usize) -> Option<&[u8]> { (**self).byte_span_at(index) }
    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> { (**self).byte_span_work_demand(index) }
}
impl JsonReadSource for str {
    fn byte_len(&self)->usize{self.len()}
    fn byte_at(&self,index:usize)->Option<u8>{self.as_bytes().get(index).copied()}
    fn byte_span_at(&self, index: usize) -> Option<&[u8]> { self.as_bytes().byte_span_at(index) }
    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> { self.as_bytes().byte_span_work_demand(index) }
}
impl JsonReadSource for [u8] {
    fn byte_len(&self)->usize{self.len()}
    fn byte_at(&self,index:usize)->Option<u8>{self.get(index).copied()}
    fn byte_span_at(&self, index: usize) -> Option<&[u8]> { (index < self.len()).then(|| &self[index..]) }
    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> { Ok((index < self.len()).then_some(1)) }
}
impl<const N:usize> JsonReadSource for semio_framework_value_persistent::list::PagedList<u8,N> {
    fn byte_len(&self)->usize{self.len()}
    fn byte_at(&self,index:usize)->Option<u8>{self.get(index).copied()}
    fn byte_work_demand(&self, index: usize) -> Result<u64, ValueError> {
        if index >= self.len() { return Ok(1); }
        self.get_source_work_demand(index).map_err(ValueError::from)
    }
    fn byte_span_at(&self, index: usize) -> Option<&[u8]> {
        self.byte_span_source_step(index, usize::MAX, u64::MAX).result.ok().flatten()
    }
    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> {
        if index >= self.len() { return Ok(None); }
        self.byte_span_source_work_demand(index, usize::MAX).map(Some).map_err(ValueError::from)
    }
}

/// 📄️ Reads the original paged octet owner using its backing tree's exact lookup quotes.
impl<const N: usize> JsonReadSource for semio_framework_value::paged::PagedBytes<N> {
    fn byte_len(&self) -> usize { self.retained_bytes().byte_len() }
    fn byte_at(&self, index: usize) -> Option<u8> { self.retained_bytes().byte_at(index) }
    fn byte_work_demand(&self, index: usize) -> Result<u64, ValueError> { self.retained_bytes().byte_work_demand(index) }
    fn byte_span_at(&self, index: usize) -> Option<&[u8]> { self.retained_bytes().byte_span_at(index) }
    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> { self.retained_bytes().byte_span_work_demand(index) }
}

/// 📄️ A fixed-capacity source range assembled one funded byte at a time without allocating.
/// The source owner must keep the original bytes immutable until this window is retired.
pub struct JsonPaidReadWindow<const N: usize> {
    source: usize,
    source_length: usize,
    start: usize,
    length: usize,
    filled: usize,
    bytes: [u8; N],
    progress: RetainedCloneProgress,
}

impl<const N: usize> JsonPaidReadWindow<N> {
    /// 📏️ Quotes the fixed source-window owner before it is constructed.
    pub fn constructor_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🧭️ Admits a fixed source range without reading source bytes.
    pub fn admit<S: JsonReadSource + ?Sized>(source: &S, start: usize, length: usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            let end = start.checked_add(length).ok_or_else(|| ValueError::invariant("JSON source window range overflow"))?;
            if end > source.byte_len() || length > N {
                return Err(ValueError::invariant("JSON source window is outside its source or fixed capacity"));
            }
            let work = u64::try_from(N).ok().and_then(|bytes| bytes.checked_add(1)).ok_or_else(|| ValueError::invariant("JSON source window work overflow"))?;
            let demand = Self::constructor_demand();
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON source window construction exceeded its original work")); }
            let window = Self::new(source, start, length)?;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            Ok(Some((window, progress)))
        })();
        match effect.performed_since(boundary) {
            Ok(work) => RetainedWorkOutcome { result, work },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }

    fn new<S: JsonReadSource + ?Sized>(source: &S, start: usize, length: usize) -> Result<Self, ValueError> {
        let source_length = source.byte_len();
        let end = start.checked_add(length).ok_or_else(|| ValueError::invariant("JSON source window range overflow"))?;
        if end > source_length || length > N {
            return Err(ValueError::invariant("JSON source window is outside its source or fixed capacity"));
        }
        Ok(Self {
            source: source as *const S as *const () as usize,
            source_length,
            start,
            length,
            filled: 0,
            bytes: [0; N],
            progress: RetainedCloneProgress::default(),
        })
    }

    fn validate<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<(), ValueError> {
        if self.source != source as *const S as *const () as usize || self.source_length != source.byte_len() {
            return Err(ValueError::invariant("JSON source window changed its original source"));
        }
        Ok(())
    }

    /// 🪪️ Confirms that this window still belongs to the exact original source.
    pub fn validate_source<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<(), ValueError> { self.validate(source) }

    /// 📍️ The absolute first source byte and number of bytes paid into this window.
    pub fn position(&self) -> (usize, usize) { (self.start, self.filled) }

    /// ✅️ Whether the full requested range has been paid.
    pub fn ready(&self) -> bool { self.filled == self.length }

    /// 📊️ The exact copied byte and item receipt from the preceding turn.
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }

    /// 📏️ Quotes the next lookup without observing any byte.
    pub fn next_demand<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        self.validate(source)?;
        if self.ready() { return Ok(None); }
        let offset = self.start + self.filled;
        let lookup = source.byte_work_demand(offset)?;
        if lookup == 0 { return Err(ValueError::invariant("JSON source quoted zero lookup work")); }
        let work = lookup.checked_add(1).ok_or_else(|| ValueError::invariant("JSON source lookup work overflow"))?;
        Ok(Some((RetirementDemand { copy_bytes: size_of::<u8>(), depth: 1, ..Default::default() }, work)))
    }

    /// ➡️ Reads at most one byte after a cancellation checkpoint and the complete original work quote.
    pub fn step<S: JsonReadSource + ?Sized>(&mut self, source: &S, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<bool, ValueError> {
        let boundary = effect.performed_boundary();
        self.progress = RetainedCloneProgress::default();
        let result = (|| {
            let Some((demand, work)) = self.next_demand(source)? else { return Ok(true) };
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(false); }
            control.checkpoint()?;
            if !effect.performed(work)? { return Err(ValueError::invariant("JSON source lookup exceeded its original work")); }
            let byte = source.byte_at(self.start + self.filled).ok_or_else(|| ValueError::invariant("JSON source byte disappeared"))?;
            self.bytes[self.filled] = byte;
            self.filled += 1;
            self.progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() };
            Ok(self.ready())
        })();
        match effect.performed_since(boundary) {
            Ok(work) => RetainedWorkOutcome { result, work },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }

    fn span_lookup<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<Option<u64>, ValueError> {
        self.validate(source)?;
        if self.ready() { return Ok(None); }
        let lookup = source.byte_span_work_demand(self.start + self.filled)?;
        if lookup == Some(0) { return Err(ValueError::invariant("JSON source quoted zero span work")); }
        Ok(lookup)
    }

    /// 🧾️ Quotes copy and lookup for one byte, with exact work known for a scalar lookup.
    pub fn fill_demand<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<Option<(RetirementDemand, u64, bool)>, ValueError> {
        let Some(lookup) = self.span_lookup(source)? else { return Ok(self.next_demand(source)?.map(|(demand, work)| (demand, work, true))); };
        let work = lookup.checked_add(1).ok_or_else(|| ValueError::invariant("JSON span work overflow"))?;
        Ok(Some((RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }, work, false)))
    }

    /// 🗂️ Copies one bounded span when available, or advances by one funded byte.
    pub fn fill<S: JsonReadSource + ?Sized>(&mut self, source: &S, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<bool, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            let Some(lookup) = self.span_lookup(source)? else { return self.step(source, control, effect).result; };
            self.progress = RetainedCloneProgress::default();
            let grant = effect.grant();
            let available = effect.remaining_work_units()?.saturating_sub(lookup).min(MAXIMUM_SPAN_COPY_BYTES) as usize;
            let maximum = (self.length - self.filled).min(grant.maximum_copy_bytes).min(available);
            let demand = RetirementDemand { copy_bytes: maximum, depth: 1, ..Default::default() };
            if grant.maximum_items == 0 || maximum == 0 || !effect.funds(demand, lookup + maximum as u64)? { return Ok(false); }
            control.checkpoint()?;
            if !effect.performed(lookup)? { return Err(ValueError::invariant("JSON span lookup exceeded its work quote")); }
            let span = source.byte_span_at(self.start + self.filled).filter(|span| !span.is_empty())
                .ok_or_else(|| ValueError::invariant("quoted JSON source span disappeared"))?;
            let count = maximum.min(span.len());
            if !effect.performed(count as u64)? { return Err(ValueError::invariant("JSON span copy exceeded its work quote")); }
            self.bytes[self.filled..self.filled + count].copy_from_slice(&span[..count]);
            self.filled += count;
            self.progress = RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() };
            Ok(self.ready())
        })();
        match effect.performed_since(boundary) { Ok(work) => RetainedWorkOutcome { result, work }, Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 } }
    }

    /// 📐️ Whether the complete paid range covers the requested in-source interval.
    pub fn covers(&self, start: usize, length: usize) -> bool {
        self.ready() && start >= self.start && start.checked_add(length).is_some_and(|end| end <= self.start + self.length)
    }

    /// 👁️ Returns a paid byte, true source EOF, or an error for an unfinished or uncovered range.
    pub fn probe(&self, index: usize) -> Result<Option<u8>, ValueError> {
        if !self.ready() || index > self.source_length { return Err(ValueError::invariant("JSON source probe is unfinished or outside its source")); }
        if index == self.source_length { return Ok(None); }
        if !self.covers(index, 1) { return Err(ValueError::invariant("JSON source probe was not paid into this window")); }
        Ok(Some(self.bytes[index - self.start]))
    }

    /// 🫳️ Borrows the completed range without exposing unpaid or uninitialized bytes.
    pub fn bytes(&self) -> Option<&[u8]> {
        self.ready().then(|| &self.bytes[..self.length])
    }
}

impl<const N: usize> semio_framework_value::retirement::RetireOwned for JsonPaidReadWindow<N> {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
    fn retirement_always_ready() -> bool { true }
}

