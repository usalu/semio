//! 🎯️ Resolve one selected model element to its exact owned BRep child without discarding placement.

use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::RetirementDemand;
use semio_plugin::Fault;
use semio_s_artifact_stdio_semio_model::schema::snapshot::{GeometryRef, SemioModelSnapshot};
use std::mem::size_of;

const SCAN_ITEMS: usize = 64;
type Identity = (usize, [u8; 32], usize, usize, usize, usize, usize, usize);

/// 🧭️ A bounded cursor over the captured pane model and its one selected object.
pub struct CadBrepSelection {
    source: OriginalSourceBinding,
    identity: Option<Identity>,
    next: usize,
    found: Option<usize>,
}

impl CadBrepSelection {
    /// 📥️ Binds this cursor to the original operation Source.
    pub fn new(cx: &StepContext<'_>) -> Self {
        Self { source: OriginalSourceBinding::borrow(cx), identity: None, next: 0, found: None }
    }

    /// ✅ Reports when the bounded scan reached the captured model extent.
    pub fn is_scanned(&self) -> bool { self.identity.is_some_and(|identity| self.next == identity.7) }

    /// 📏️ Quotes the next captured identity or bounded model-row cursor update.
    pub fn demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: if self.identity.is_none() { size_of::<Option<Identity>>() } else { size_of::<usize>() + size_of::<Option<usize>>() }, depth: 1, ..Default::default() }
    }

    /// ⏭️ Reborrows the exact selected model row; unrepresented placements are refused.
    pub fn advance<'a>(&mut self, model: &'a SemioModelSnapshot, revision: [u8; 32], slot: &'static str, branch: &str, granularity: &str, ids: &[String], cx: &mut StepContext<'_>) -> Result<Option<&'a str>, OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(Fault::from("cad.export.brep-selection-source").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        if !(granularity.is_empty() || granularity == "object") || ids.len() != 1 || ids[0].is_empty() || ids[0].len() > 1024 { return Err(Fault::from("cad.export.brep-select-one-object").into()); }
        if slot.is_empty() || branch.is_empty() || branch.len() > 1024 { return Err(Fault::from("cad.export.brep-selection-branch").into()); }
        let id = ids[0].as_str();
        let identity = (model as *const SemioModelSnapshot as usize, revision, slot.as_ptr() as usize, branch.as_ptr() as usize, branch.len(), id.as_ptr() as usize, id.len(), model.elements.len());
        if self.identity.is_some_and(|held| held != identity) { return Err(Fault::from("cad.export.brep-selection-changed").into()); }
        if self.identity.is_none() {
            if !cx.retained_work_can_enter(self.demand()) || !cx.charge_retained_item(self.demand().copy_bytes, 0, 0)? { return Ok(None); }
            self.identity = Some(identity);
            return Ok(None);
        }
        if self.next < model.elements.len() {
            let count = SCAN_ITEMS.min(cx.fuel_remaining().saturating_sub(1).min(usize::MAX as u64) as usize).min(model.elements.len() - self.next);
            if count == 0 || !cx.retained_work_can_enter(self.demand()) || !cx.charge_retained_item(self.demand().copy_bytes, 0, 0)? { return Ok(None); }
            let start = self.next;
            let end = start + count;
            while self.next < end {
                if model.elements[self.next].id == id {
                    if self.found.replace(self.next).is_some() {
                        cx.consume_fuel((self.next - start + 1) as u64);
                        let mut failure = OriginalTurnFailure::from(Fault::from("cad.export.brep-selection-ambiguous"));
                        failure.effects = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: self.demand().copy_bytes, ..Default::default() };
                        return Err(failure);
                    }
                }
                self.next += 1;
            }
            cx.consume_fuel(count as u64);
            return Ok(None);
        }
        let row = self.found.and_then(|index| model.elements.get(index)).ok_or_else(|| Fault::from("cad.export.brep-selection-missing"))?;
        if row.spatial_id.is_some() || row.placement != Default::default() { return Err(Fault::from("cad.export.brep-placement-unrepresentable").into()); }
        match &row.geometry {
            GeometryRef::Brep { brep_id } if !brep_id.trim().is_empty() => Ok(Some(brep_id)),
            _ => Err(Fault::from("cad.export.brep-selection-no-source").into()),
        }
    }
}
