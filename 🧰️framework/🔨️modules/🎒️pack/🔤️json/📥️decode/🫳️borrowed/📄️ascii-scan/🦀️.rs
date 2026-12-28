//! 🔎️ A bounded, paid ASCII-prefix scan over one immutable original source.
use super::JsonReadSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};

/// 🧾️ One paid scan reports bytes accepted before the first non-ASCII byte.
pub struct AsciiPrefixStep { pub examined: usize, pub progress: RetainedCloneProgress }
/// 🪪️ A fixed-source prefix cursor; the caller must keep the original owner immutable and alive.
pub struct AsciiPrefixCursor { source: usize, length: usize, position: usize, stopped: bool }

impl AsciiPrefixCursor {
    /// 🌱️ Binds a source object without retaining a reference or allocating.
    pub fn new<S: JsonReadSource + ?Sized>(source: &S) -> Result<Self, ValueError> {
        Ok(Self { source: source as *const S as *const () as usize, length: source.byte_len(), position: 0, stopped: false })
    }
    pub fn position(&self) -> usize { self.position }
    pub fn stopped(&self) -> bool { self.stopped }
    pub fn finished(&self) -> bool { self.stopped || self.position == self.length }
    fn validate<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<(), ValueError> {
        if self.source != source as *const S as *const () as usize || self.length != source.byte_len() {
            return Err(ValueError::invariant("ASCII prefix source changed"));
        }
        Ok(())
    }
    fn quote<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<Option<(RetirementDemand, u64, bool)>, ValueError> {
        self.validate(source)?;
        if self.finished() { return Ok(None); }
        let span = source.byte_span_work_demand(self.position)?;
        let lookup = match span { Some(work) => work, None => source.byte_work_demand(self.position)? };
        if lookup == 0 { return Err(ValueError::invariant("ASCII prefix source quoted zero lookup work")); }
        let work = lookup.checked_add(2).ok_or_else(|| ValueError::invariant("ASCII prefix work overflow"))?;
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
        Ok(Some((demand, work, span.is_some())))
    }
    /// 📐️ Quotes one source lookup, one examined byte and one cursor transition.
    pub fn next_demand<S: JsonReadSource + ?Sized>(&self, source: &S) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        Ok(self.quote(source)?.map(|(demand, work, _)| (demand, work)))
    }
    /// ⏩️ Pays for each leaf lookup and examined byte before committing one bounded prefix turn.
    pub fn step<S: JsonReadSource + ?Sized>(&mut self, source: &S, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<AsciiPrefixStep>> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            let Some((demand, minimum, span)) = self.quote(source)? else { return Ok(None); };
            if maximum == 0 || effect.grant().maximum_items == 0 || effect.remaining_work_units()? < minimum || !effect.funds(demand, minimum)? { return Ok(None); }
            let lookup = minimum - 2;
            if !effect.performed(lookup)? { return Err(ValueError::invariant("ASCII source lookup exceeded Work")); }
            let available = usize::try_from(effect.remaining_work_units()?.saturating_sub(1)).unwrap_or(usize::MAX);
            let limit = maximum.min(256).min(available).min(self.length - self.position);
            if limit == 0 { return Err(ValueError::invariant("ASCII scan lost its admitted Work")); }
            let (accepted, examined, stopped) = if span {
                let bytes = source.byte_span_at(self.position).filter(|bytes| !bytes.is_empty())
                    .ok_or_else(|| ValueError::invariant("ASCII source span disappeared"))?;
                let bytes = &bytes[..limit.min(bytes.len())];
                match bytes.iter().position(|byte| *byte >= 0x80) {
                    Some(index) => (index, index + 1, true),
                    None => (bytes.len(), bytes.len(), false),
                }
            } else {
                let byte = source.byte_at(self.position).ok_or_else(|| ValueError::invariant("ASCII source byte disappeared"))?;
                (usize::from(byte < 0x80), 1, byte >= 0x80)
            };
            if !effect.performed(examined as u64)? || !effect.performed(1)? {
                return Err(ValueError::invariant("ASCII scan exceeded its admitted Work"));
            }
            self.position += accepted;
            self.stopped = stopped;
            Ok(Some(AsciiPrefixStep { examined, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }))
        })();
        match effect.performed_since(boundary) {
            Ok(work) => RetainedWorkOutcome { result, work },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
