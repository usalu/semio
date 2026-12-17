//! 📏️ Original-Source bounded preflight for IFC catalogue index inputs.
use super::*;
use semio_framework_job::OriginalSourceBinding;
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::{IFC_IDENTIFIER_BYTES, IFC_TEXT_BYTES};
use semio_s_artifact_norm_iso16757_model::part_1::Catalogue;

/// 📊️ Outcome of one funded input inspection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfcPreflightStep { Pending, Progress, Ready }

/// 🧮️ Allocation-free cursor over the fixed context and indexed catalogue rows.
#[derive(Default)]
pub struct IfcCataloguePreflight {
    binding: Option<OriginalSourceBinding>,
    snapshot: usize,
    generation: u64,
    revision: [u8; 32],
    limit: usize,
    phase: u8,
    index: usize,
    nested: usize,
    rows: usize,
    bytes: usize,
    ready: bool,
}

fn row_total(fields: &[(&str, usize)], prior: usize, limit: usize) -> Option<usize> {
    if prior > limit { return None; }
    fields.iter().try_fold(prior, |total, (value, maximum)| {
        if value.len() > *maximum { return None; }
        total.checked_add(value.len()).filter(|sum| *sum <= limit)
    })
}

fn row(c: &Catalogue, phase: u8, index: usize) -> Option<[(&str, usize); 6]> {
    let id = IFC_IDENTIFIER_BYTES;
    let text = IFC_TEXT_BYTES;
    let empty = ("", 0);
    match phase {
        0 if index == 0 => Some([(&c.id.0, id), (&c.metadata.names.preferred.text, id), (&c.manufacturer.id, id), (&c.manufacturer.names.preferred.text, id), (&c.dictionary.id, id), (&c.dictionary.version, id)]),
        1 => c.product_classes.get(index).map(|v| [(v.id.as_str(), id), (v.names.preferred.text.as_str(), id), empty, empty, empty, empty]),
        2 => c.product_series.get(index).map(|v| [(v.id.as_str(), id), (v.class_id.as_str(), id), empty, empty, empty, empty]),
        3 => c.property_definitions.get(index).map(|v| [(v.id.as_str(), id), empty, empty, empty, empty, empty]),
        4 => c.products.get(index).map(|v| [(v.id.as_str(), id), (v.series_id.as_str(), id), (v.names.preferred.text.as_str(), id), empty, empty, empty]),
        5 => c.descriptive_objects.get(index).map(|v| [(v.id.as_str(), id), (v.uri.as_str(), text), (v.media_type.as_str(), id), empty, empty, empty]),
        _ => None,
    }
}

fn nested_row(c: &Catalogue, product: usize, property: usize) -> Option<[(&str, usize); 1]> {
    c.products.get(product)?.static_properties.get(property).map(|value| [(value.definition_id.as_str(), IFC_IDENTIFIER_BYTES)])
}

impl IfcCataloguePreflight {
    /// 📏️ Reports the paid inspection steps and input bytes so far.
    pub fn progress(&self) -> (usize, usize) { (self.rows, self.bytes) }

    /// ⏭️ Inspects at most one source row without allocating, retaining state on denied funding.
    pub fn step(&mut self, read: &SnapshotRead<Iso16757Snapshot>, maximum: usize, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<IfcPreflightStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC preflight cancelled").into()); }
        if maximum == 0 || !read.commit_authority_matches(generation, revision) { return Err(invalid("IFC preflight authority or input budget is invalid").into()); }
        if let Some(binding) = &self.binding {
            if !binding.matches(cx) || self.snapshot != read.get() as *const _ as usize || self.generation != generation || self.revision != revision || self.limit != maximum {
                return Err(invalid("IFC preflight original source changed").into());
            }
        }
        if self.ready { return Ok(IfcPreflightStep::Ready); }
        let c = &read.get().catalogue;
        let (mut phase, mut index, mut nested) = (self.phase, self.index, self.nested);
        while phase < 6 && row(c, phase, index).is_none() { phase += 1; index = 0; nested = 0; }
        let complete = phase == 6 && index == c.products.len();
        let fields = if phase < 6 { Some(row(c, phase, index).expect("bounded row")) } else { None };
        let total = if let Some(fields) = fields {
            row_total(&fields, self.bytes, maximum)
        } else if let Some(fields) = nested_row(c, index, nested) {
            nested = nested.checked_add(1).ok_or_else(|| invalid("IFC preflight property index overflow"))?;
            row_total(&fields, self.bytes, maximum)
        } else {
            if !complete { index = index.checked_add(1).ok_or_else(|| invalid("IFC preflight product index overflow"))?; nested = 0; }
            Some(self.bytes)
        }.ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "IFC catalogue input exceeds its byte budget"))?;
        let next_rows = if complete { self.rows } else { self.rows.checked_add(1).ok_or_else(|| invalid("IFC preflight row count overflow"))? };
        if phase < 6 { index = index.checked_add(1).ok_or_else(|| invalid("IFC preflight index overflow"))?; }

        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if cx.should_yield() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(IfcPreflightStep::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        if self.binding.is_none() {
            self.binding = Some(OriginalSourceBinding::borrow(cx));
            self.snapshot = read.get() as *const _ as usize;
            self.generation = generation;
            self.revision = revision;
            self.limit = maximum;
        }
        self.phase = phase;
        if complete { self.ready = true; return Ok(IfcPreflightStep::Ready); }
        self.index = index;
        self.nested = nested;
        self.rows = next_rows;
        self.bytes = total;
        Ok(IfcPreflightStep::Progress)
    }

    pub(super) fn ready_for(&self, read: &SnapshotRead<Iso16757Snapshot>, generation: u64, revision: [u8; 32], cx: &StepContext<'_>) -> bool {
        self.ready && self.binding.as_ref().is_some_and(|binding| binding.matches(cx)) && self.snapshot == read.get() as *const _ as usize && self.generation == generation && self.revision == revision && read.commit_authority_matches(generation, revision)
    }
}

#[cfg(test)]
#[path = "🧪️tests/catalogue-budget.rs"]
mod tests;
