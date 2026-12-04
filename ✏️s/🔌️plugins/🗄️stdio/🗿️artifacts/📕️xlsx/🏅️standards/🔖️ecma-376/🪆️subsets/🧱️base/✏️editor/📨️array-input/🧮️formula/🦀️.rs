//! 🧮 Transfers a validated array expression without allocating another body.
use super::{ArrayCommandFields, ArrayFieldStatus, ArrayFieldValidation, OriginalSourceBinding, OriginalTurnFailure, RetirementDemand, StepContext, ValueError, paid_input_step};
use std::mem::{size_of, take};

#[derive(semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value")]
struct FormulaBytes {
    bytes: Option<Vec<u8>>,
    shifted: usize,
}

impl FormulaBytes {
    fn from_validated(value: String) -> Self {
        assert!(value.starts_with('='), "compaction requires an ASCII prefix");
        Self { bytes: Some(value.into_bytes()), shifted: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.as_ref().map_or(0, |bytes| bytes.len() - 1 - self.shifted)
    }

    fn shift(&mut self, count: usize) {
        let start = self.shifted;
        let end = start + count.min(self.remaining());
        if start == end { return; }
        self.bytes.as_mut().expect("active formula bytes").copy_within(start + 1..end + 1, start);
        self.shifted = end;
    }

    /// 🔤 The initialized prefix is the original UTF-8 suffix once every byte has moved.
    fn take_complete(&mut self) -> Option<String> {
        if self.remaining() != 0 { return None; }
        let mut bytes = self.bytes.take()?;
        bytes.truncate(self.shifted);
        Some(unsafe { String::from_utf8_unchecked(bytes) })
    }
}

/// 📦 Owns the original formula backing through compaction, transfer or retirement.
#[derive(semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value")]
pub struct ArrayFormulaTransfer {
    formula: FormulaBytes,
    bounds: (u32, u32, u32, u32),
    source: OriginalSourceBinding,
}

impl ArrayFormulaTransfer {
    /// 📏 Quotes the two original headers before conversion to byte custody.
    pub fn begin_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🧷 Accepts only the expression and range certified by this cursor.
    pub fn begin(
        fields: &mut ArrayCommandFields, validation: &ArrayFieldValidation, output: &mut Option<Self>,
        source: OriginalSourceBinding, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let ArrayFieldStatus::Ready(bounds) = validation.status(&fields.range, &fields.value) else {
            return Err(ValueError::invariant("array formula transfer requires its validated original input").into());
        };
        if !fields.value.starts_with('=') {
            return Err(ValueError::invariant("validated array formula lost its ASCII prefix").into());
        }
        if !source.matches(cx) || output.is_some() {
            return Err(ValueError::invariant("array formula transfer requires its original source and an empty destination").into());
        }
        paid_input_step(cx, Self::begin_demand(), 1, || {
            *output = Some(Self { formula: FormulaBytes::from_validated(take(&mut fields.value)), bounds, source });
        })
    }

    pub(super) fn ready(&self) -> bool { self.formula.remaining() == 0 }

    pub fn bounds(&self) -> (u32, u32, u32, u32) { self.bounds }

    /// 📐 Quotes only the next bounded prefix transfer and its offset.
    pub fn copy_demand(&self, copy_bytes: usize, work: u64) -> (RetirementDemand, u64) {
        let metadata = size_of::<usize>();
        let remaining = self.formula.remaining();
        if remaining == 0 { return (RetirementDemand::default(), 0); }
        let count = remaining.min(4096).min(copy_bytes.saturating_sub(metadata))
            .min(usize::try_from(work).unwrap_or(usize::MAX)).max(1);
        (RetirementDemand { copy_bytes: metadata + count, depth: 1, ..Default::default() }, count as u64)
    }

    /// ⏭ Moves a funded contiguous portion of the suffix in the original allocation.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.source.matches(cx) || self.formula.bytes.is_none() {
            return Err(ValueError::invariant("array formula transfer lost its source or backing").into());
        }
        let (demand, work) = self.copy_demand(cx.retained_grant().maximum_copy_bytes, cx.fuel_remaining());
        if work != 0 { paid_input_step(cx, demand, work, || self.formula.shift(work as usize))?; }
        Ok(self.formula.remaining() == 0)
    }

    /// 📏 Quotes removal of byte custody and transfer of the finished String header.
    pub fn take_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Vec<u8>>>() + size_of::<Option<String>>(), depth: 1, ..Default::default() }
    }

    /// 📤 Transfers the complete formula once into the caller's mutation intake.
    pub fn take(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.source.matches(cx) || self.formula.bytes.is_none() || output.is_some() {
            return Err(ValueError::invariant("array formula output requires its original source and an empty destination").into());
        }
        if self.formula.remaining() != 0 { return Ok(false); }
        paid_input_step(cx, Self::take_demand(), 1, || *output = self.formula.take_complete())
    }
}

#[cfg(test)]
#[path = "🧪️/🦀️.rs"]
mod tests;
