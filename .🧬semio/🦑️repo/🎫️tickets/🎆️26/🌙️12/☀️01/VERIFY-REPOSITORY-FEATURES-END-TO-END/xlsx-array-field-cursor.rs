//! 🧮 Ticket-local incremental array range and formula validation; not installed.
use std::mem::size_of;
use super::ArrayRangeCursor;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grant { pub copy: usize, pub capacity: usize, pub release: usize, pub work: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure { ChangedSource, InvalidRange, InvalidFormula, Allocation, CapacityExceeded, Closing }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Bind, Leading, Trailing, Range, FormulaPrefix, FormulaWhitespace, Allocate, Copy, Ready, Closing, Closed, Failed }
/// 🧭 Retains only cursor metadata and the output formula; the original command remains with its owner.
pub struct ArrayFieldsCursor {
    phase: Phase, identity: Option<(usize, usize, usize, usize)>, start: usize, end: usize,
    scan: usize, copy: usize, range: ArrayRangeCursor, failure: Option<Failure>, bounds: Option<(u32,u32,u32,u32)>, formula: Option<String>,
}
/// 📦 Carries the validated range and original sheet-name allocation to retained work.
pub struct ValidatedArrayFields {
    sheet: String,
    bounds: (u32, u32, u32, u32),
    formula: String,
}

impl ValidatedArrayFields {
    /// 📤 Splits the funded handoff into the worksheet and formula owners.
    pub fn into_parts(self) -> (String, (u32, u32, u32, u32), String) {
        (self.sheet, self.bounds, self.formula)
    }
}

impl Default for ArrayFieldsCursor {
    fn default() -> Self { Self { phase: Phase::Bind, identity: None, start: 0, end: 0, scan: 0, copy: 0, range: ArrayRangeCursor::default(), failure: None, bounds: None, formula: None } }
}
fn header(bytes: usize) -> Grant { Grant { copy: bytes, work: 1, ..Default::default() } }
fn allows(grant: Grant, quote: Grant) -> bool { grant.copy >= quote.copy && grant.capacity >= quote.capacity && grant.release >= quote.release && grant.work >= quote.work }
impl ArrayFieldsCursor {
    /// 📏 Quotes the next indivisible turn, including formula backing or retirement.
    pub fn demand(&self, value: &str) -> Grant {
        match self.phase {
            Phase::Bind => header(size_of::<Option<(usize,usize,usize,usize)>>() + 2 * size_of::<usize>() + size_of::<Phase>()),
            Phase::Leading | Phase::Trailing | Phase::FormulaWhitespace => header(size_of::<usize>() + size_of::<Phase>() + size_of::<Option<Failure>>()),
            Phase::Range => header(size_of::<ArrayRangeCursor>() + size_of::<Option<(u32,u32,u32,u32)>>() + size_of::<Phase>() + size_of::<Option<Failure>>()),
            Phase::FormulaPrefix => header(size_of::<usize>() + size_of::<Phase>() + size_of::<Option<Failure>>()),
            Phase::Allocate => Grant { copy: size_of::<Option<String>>() + size_of::<usize>() + size_of::<Phase>() + size_of::<Option<Failure>>(), capacity: value.len().saturating_sub(1), work: 1, ..Default::default() },
            Phase::Copy => header(size_of::<String>() + size_of::<usize>() + size_of::<Phase>() + value.get(self.copy..).and_then(|s| s.chars().next()).map_or(0, char::len_utf8)),
            Phase::Closing if self.formula.is_some() => Grant { copy: size_of::<Option<String>>() + size_of::<Phase>(), release: self.formula.as_ref().unwrap().capacity(), work: 1, ..Default::default() },
            Phase::Closing => header(size_of::<Phase>()),
            _ => Grant::default(),
        }
    }
    /// ⏭ Performs at most one quoted scalar, parser byte, allocation, or output-copy turn.
    pub fn step(&mut self, range: &str, value: &str, grant: Grant) -> Result<bool, Failure> {
        if matches!(self.phase, Phase::Closing | Phase::Closed) { return Err(Failure::Closing); }
        if self.phase == Phase::Failed { return Err(self.failure.unwrap()); }
        if self.identity.is_some_and(|id| id != (range.as_ptr() as usize, range.len(), value.as_ptr() as usize, value.len())) { return Err(Failure::ChangedSource); }
        if self.phase == Phase::Ready { return Ok(true); }
        if !allows(grant, self.demand(value)) { return Ok(false); }
        match self.phase {
            Phase::Bind => { self.identity = Some((range.as_ptr() as usize,range.len(),value.as_ptr() as usize,value.len())); self.start = 0; self.end = range.len(); self.phase = Phase::Leading; }
            Phase::Leading => match range[self.start..self.end].chars().next() {
                Some(c) if c.is_whitespace() => self.start += c.len_utf8(),
                _ => self.phase = Phase::Trailing,
            },
            Phase::Trailing => match range[self.start..self.end].chars().next_back() {
                Some(c) if c.is_whitespace() => self.end -= c.len_utf8(),
                _ => self.phase = Phase::Range,
            },
            Phase::Range => {
                let (_, done) = self.range.advance(&range[self.start..self.end], 1);
                if done { self.bounds = self.range.bounds(); if self.bounds.is_none() { self.failure = Some(Failure::InvalidRange); self.phase = Phase::Failed; return Err(Failure::InvalidRange); } self.phase = Phase::FormulaPrefix; }
            }
            Phase::FormulaPrefix => {
                if !value.starts_with('=') { self.failure = Some(Failure::InvalidFormula); self.phase = Phase::Failed; return Err(Failure::InvalidFormula); }
                self.scan = 1; self.phase = Phase::FormulaWhitespace;
            }
            Phase::FormulaWhitespace => match value[self.scan..].chars().next() {
                None => { self.failure = Some(Failure::InvalidFormula); self.phase = Phase::Failed; return Err(Failure::InvalidFormula); }
                Some(c) if c.is_whitespace() => self.scan += c.len_utf8(),
                Some(_) => self.phase = Phase::Allocate,
            },
            Phase::Allocate => {
                let mut formula = String::new();
                if formula.try_reserve_exact(value.len() - 1).is_err() { self.failure = Some(Failure::Allocation); self.phase = Phase::Failed; return Err(Failure::Allocation); }
                let actual = formula.capacity(); self.formula = Some(formula); self.copy = 1;
                if actual > grant.capacity { self.failure = Some(Failure::CapacityExceeded); self.phase = Phase::Failed; return Err(Failure::CapacityExceeded); }
                self.phase = Phase::Copy;
            }
            Phase::Copy => match value[self.copy..].chars().next() {
                Some(c) => { self.formula.as_mut().unwrap().push(c); self.copy += c.len_utf8(); }
                None => self.phase = Phase::Ready,
            },
            _ => unreachable!(),
        }
        Ok(self.phase == Phase::Ready)
    }
    /// 📏 Quotes the final formula and bounds ownership transfer.
    pub fn take_demand() -> Grant { header(size_of::<Option<String>>() + size_of::<Option<(u32,u32,u32,u32)>>() + size_of::<Phase>()) }
    /// 📤 Transfers the complete formula only after the caller has funded this header move.
    pub fn take(&mut self, grant: Grant) -> Option<((u32,u32,u32,u32), String)> {
        if self.phase != Phase::Ready || !allows(grant, Self::take_demand()) { return None; }
        self.phase = Phase::Closed;
        Some((self.bounds.take().unwrap(), self.formula.take().unwrap()))
    }
    /// 📏 Quotes the validated formula and original sheet header transfer.
    pub fn take_prefix_demand() -> Grant {
        header(Self::take_demand().copy + size_of::<Option<String>>() + size_of::<Option<ValidatedArrayFields>>())
    }

    /// 🧷 Transfers the original sheet and prepared formula only after the combined quote is funded.
    pub fn take_prefix(&mut self, sheet: &mut Option<String>, grant: Grant) -> Option<ValidatedArrayFields> {
        if sheet.is_none() || !allows(grant, Self::take_prefix_demand()) { return None; }
        let (bounds, formula) = self.take(grant)?;
        Some(ValidatedArrayFields { sheet: sheet.take().expect("checked sheet owner"), bounds, formula })
    }

    /// 🛑 Seals the cursor; the enclosing retained owner funds the state transition.
    pub fn begin_close(&mut self) { self.phase = Phase::Closing; }
    /// ♻ Releases at most one formula allocation under its exact actual-capacity quote.
    pub fn close_step(&mut self, grant: Grant) -> bool {
        if self.phase == Phase::Closed { return true; }
        if self.phase != Phase::Closing || !allows(grant, self.demand("")) { return false; }
        if self.formula.is_some() { self.formula.take(); } else { self.phase = Phase::Closed; }
        self.phase == Phase::Closed
    }
}
