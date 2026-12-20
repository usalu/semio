//! 📏️ Work-funded widths of retained XML document fields.

use super::{fields::Field, measure::PagedEscapeMeasure};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

#[derive(Clone, Copy)]
enum Phase { Quote, Measure { depth: usize, work: u64 }, Done }

pub(crate) struct FieldMeasure { field: Field, measure: PagedEscapeMeasure, phase: Phase }

impl FieldMeasure {
    pub(crate) fn new(field: Field, mode: EscapeMode) -> Self { Self { field, measure: PagedEscapeMeasure::new(mode), phase: Phase::Quote } }
    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }
    pub(crate) fn bytes(&self) -> usize { self.measure.bytes() }
    pub(crate) fn characters(&self) -> usize { self.measure.characters() }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        match self.phase {
            Phase::Quote => {
                let depth = self.field.depth(document)?;
                let work = self.field.work_demand(document)?.checked_add(2).ok_or_else(|| ValueError::invariant("XML field Work overflow"))?;
                Ok((RetirementDemand { depth, ..Default::default() }, work))
            }
            Phase::Measure { depth, work } => Ok((RetirementDemand { depth, ..Default::default() }, work)),
            Phase::Done => Ok((RetirementDemand::default(), 0)),
        }
    }

    pub(crate) fn advance(&mut self, document: &RetainedXmlDocument, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<()>, ValueError> {
        if self.is_done() { return Ok(Some(())); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let depth = self.field.depth(document)?;
        let lookup = self.field.work_demand(document)?;
        let text = self.field.text(document, effect)?;
        match self.phase {
            Phase::Quote => {
                if !effect.performed(1)? { return Err(ValueError::invariant("XML width quote exceeded Work")); }
                let (nested_depth, nested_work) = self.measure.next_quote(text)?;
                let combined = lookup.checked_add(nested_work).and_then(|value| value.checked_add(2)).ok_or_else(|| ValueError::invariant("XML field Work overflow"))?;
                if !effect.performed(1)? { return Err(ValueError::invariant("XML width state exceeded Work")); }
                self.phase = if nested_work == 0 { Phase::Done } else { Phase::Measure { depth: depth.max(nested_depth), work: combined } };
            }
            Phase::Measure { .. } => {
                let remaining = effect.remaining_work_units()?.checked_sub(2).ok_or_else(|| ValueError::invariant("XML width state Work is absent"))?;
                let grant = effect.grant();
                { let mut nested = effect.nested_within(grant, remaining); self.measure.advance(text, &mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML width made no progress"))?;
                if !effect.performed(2)? { return Err(ValueError::invariant("XML width completion exceeded Work")); }
                self.phase = if self.measure.is_done(text) { Phase::Done } else { Phase::Quote };
            }
            Phase::Done => unreachable!(),
        }
        Ok(Some(()))
    }
}
