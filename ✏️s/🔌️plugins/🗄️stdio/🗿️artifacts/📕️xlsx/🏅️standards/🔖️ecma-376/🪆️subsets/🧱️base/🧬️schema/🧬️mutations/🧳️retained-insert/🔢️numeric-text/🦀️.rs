//! 🔢️ Funded text for an original authored direct cell value.

use super::xlsx_model::snapshot::XlsxCellValue;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use std::{io::{Cursor, Write}, mem::size_of};

const MAX_NUMBER_BYTES: usize = 384;
const FORMAT_WORK: u64 = 1024;

/// 🔢️ Owns bounded numeric formatting and a separately paid output string.
pub struct ScalarNumericText {
    source: (u64, usize, usize, usize),
    bytes: [u8; MAX_NUMBER_BYTES],
    length: usize,
    output: Option<String>,
    failed: bool,
    terminal: bool,
}

impl ScalarNumericText {
    /// 📏️ Quotes the fixed source read and bounded numeric formatting.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + MAX_NUMBER_BYTES, depth: 1, ..Default::default() } }
    /// ⛽️ Quotes formatting work independently of the authored number's spelling.
    pub fn receive_work() -> u64 { FORMAT_WORK }

    /// 🎯 Reports whether the original direct value has a canonical value element.
    pub fn supports(value: &XlsxCellValue) -> bool {
        matches!(value, XlsxCellValue::Boolean(_))
            || matches!(value, XlsxCellValue::Number(number) if number.is_finite())
    }

    /// ⛽ Quotes the work for the exact typed input.
    pub fn source_work(value: &XlsxCellValue) -> u64 {
        if matches!(value, XlsxCellValue::Boolean(_)) { 8 } else { Self::receive_work() }
    }

    /// 📥️ Formats the original direct value into inline storage without allocating.
    pub fn receive(source: RetainedCloneRef<'_, XlsxCellValue>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("scalar numeric source slot is occupied")); }
        let demand = Self::receive_demand();
        let work = Self::source_work(source.get());
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(work)? { return Err(ValueError::invariant("scalar numeric format exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let mut bytes = [0; MAX_NUMBER_BYTES];
        let length = match source.get() {
            XlsxCellValue::Number(number) if number.is_finite() => {
                let mut cursor = Cursor::new(&mut bytes[..]);
                write!(cursor, "{number}").map_err(|_| ValueError::invariant("scalar numeric text exceeds inline storage").with_retained_progress(receipt))?;
                cursor.position() as usize
            }
            XlsxCellValue::Boolean(flag) => { bytes[0] = if *flag { b'1' } else { b'0' }; 1 }
            _ => return Err(ValueError::invariant("scalar authored value has no supported direct XML spelling").with_retained_progress(receipt)),
        };
        *output = Some(Self { source: source.reference_identity(), bytes, length, output: None, failed: false, terminal: false });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    /// 📏️ Quotes either one empty string allocation or one ASCII byte copy.
    pub fn next_demand(&self, source: RetainedCloneRef<'_, XlsxCellValue>) -> Result<Option<RetirementDemand>, ValueError> {
        if self.source != source.reference_identity() || self.failed || self.terminal { return Err(ValueError::invariant("scalar numeric source changed or closed")); }
        let (copy_bytes, capacity_bytes) = match &self.output {
            None => (size_of::<Option<String>>() + size_of::<bool>(), self.length),
            Some(value) if value.len() < self.length => (size_of::<String>() + 1, 0),
            Some(_) => return Ok(None),
        };
        Ok(Some(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }))
    }

    /// ⏭️ Admits one allocation or one byte while holding the same original value source.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, XlsxCellValue>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(demand) = self.next_demand(source)? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if self.output.is_none() && effect.actual().is_some() { return Err(ValueError::invariant("scalar numeric allocation marker is occupied")); }
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar numeric text exceeded Work")); }
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if let Some(value) = self.output.as_mut() {
            value.push(self.bytes[value.len()] as char);
            return Ok(if value.len() == self.length { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) });
        }
        *effect.actual() = Some(0);
        let mut value = String::new();
        if value.try_reserve_exact(self.length).is_err() { self.failed = true; return Err(ValueError::invariant("scalar numeric allocation failed").with_retained_progress(receipt)); }
        let actual = value.capacity();
        *effect.actual() = Some(actual);
        receipt.retained_capacity_bytes = actual;
        self.output = Some(value);
        if actual < self.length || actual > grant.maximum_capacity_bytes { self.failed = true; return Err(ValueError::invariant("scalar numeric allocation differed from its grant").with_retained_progress(receipt)); }
        Ok(RetainedCloneStep::Progress(receipt))
    }

    /// 📏️ Quotes transfer of the finished original-owned string.
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<String>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📤️ Transfers the finished text to an empty caller slot without copying its payload.
    pub fn take(&mut self, source: RetainedCloneRef<'_, XlsxCellValue>, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.source != source.reference_identity() || self.failed || self.terminal || output.is_some() || self.output.as_ref().is_none_or(|value| value.len() != self.length) { return Err(ValueError::invariant("scalar numeric text is not ready to transfer")); }
        let demand = Self::take_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar numeric transfer exceeded Work")); }
        *output = self.output.take(); self.terminal = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// ✅️ Reports that this cursor has transferred or released its allocation.
    pub fn is_terminal(&self) -> bool { self.terminal }

    /// 📉️ Quotes release of the unfinished paid string without touching the original value.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.terminal { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<bool>(), release_bytes: self.output.as_ref().map_or(0, String::capacity), depth: 1, ..Default::default() }
    }
    /// ♻️ Returns the owned capacity and seals the cursor independently of the original source.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.terminal { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar numeric close exceeded Work")); }
        drop(self.output.take()); self.terminal = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
    }
}

impl Drop for ScalarNumericText {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.output.is_none(), "scalar numeric text requires paid retirement or transfer"); }
}
