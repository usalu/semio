//! 🧱️ Original paid construction of a box session and unpublished topology.
use super::{GeometryOperations, SessionCapture, SessionConstructionCursor, SolidPrimitive, SolidPublication};
use semio_framework_job::{Generation, OperationId, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Identity { operation: OperationId, generation: Generation, parent: usize, recipient: usize, cancel: usize, clock: usize, epoch: Option<u64> }
impl Identity {
    pub(super) fn read(cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        Ok(Self { operation: cx.operation(), generation: cx.generation(), parent: cx.original_source_parent()?.source_identity()?, recipient: cx.original_recipient_identity(), cancel: cx.original_cancel_token() as *const _ as usize, clock: cx.clock_source() as usize, epoch: cx.original_source_epoch() })
    }
}

/// 🪪️ Carries the exact original source binding across the topology handoff.
pub struct BoxSessionSource { pub(super) identity: Identity }
impl BoxSessionSource {
    /// 🧭️ Verifies the source and recipient that paid for the original session.
    pub fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.identity != Identity::read(cx)? { return Err(ValueError::invariant("box session requires its original source and recipient").into()); }
        Ok(())
    }
}

/// 🏗️ Retains a real session and unpublished box until paid handoff or cancellation.
pub struct BoxSessionTopology { identity: Identity, dimensions: [f64; 3], constructor: SessionConstructionCursor, capture: Option<SessionCapture>, solid: Option<SolidPublication>, closing: bool, done: bool }
impl BoxSessionTopology {
    /// 🎟️ Admits the original construction frame with positive finite XYZ dimensions.
    pub fn admit(operations: &'static dyn GeometryOperations, dimensions: [f64; 3], cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let identity = Identity::read(cx)?;
        if dimensions.iter().any(|value| !value.is_finite() || *value <= 0.0) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "positive finite box dimensions required").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() };
        if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        Ok(Some(Self { identity, dimensions, constructor: SessionConstructionCursor::new(operations), capture: None, solid: None, closing: false, done: false }))
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.identity != Identity::read(cx)? { return Err(ValueError::invariant("box session requires its original source and recipient").into()); }
        Ok(())
    }
    /// 🧭️ Identifies the current bounded construction phase.
    pub fn phase(&self) -> &'static str {
        if self.capture.is_none() { "birth" } else if self.solid.is_none() { "session" } else if self.solid.as_ref().unwrap().topology_ready() { "ready" } else { "topology" }
    }
    /// 📏️ Quotes the next original construction turn.
    pub fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.done { return Ok(Default::default()); }
        if self.closing { return self.close_demand(body); }
        let Some(capture) = self.capture.as_ref() else {
            let mut demand = self.constructor.next_demand(body)?;
            if self.constructor.phase() == 9 { demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Option<SessionCapture>>()).ok_or_else(|| ValueError::invariant("box session handoff demand overflow"))?; }
            return Ok(demand);
        };
        let Some(solid) = self.solid.as_ref() else { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<SolidPublication>(), depth: 1, ..Default::default() }); };
        if solid.topology_ready() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<SessionCapture>() + std::mem::size_of::<SolidPublication>() + std::mem::size_of::<BoxSessionSource>(), depth: 1, ..Default::default() }); }
        capture.solid_primitive_demand(solid, false, body)
    }
    /// ⏭️ Advances one original session birth, plan birth or topology step.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.done || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "box session construction cancelled").into()); }
        if self.capture.is_none() {
            if !cx.retained_work_can_enter(self.next_demand(cx.retained_grant().maximum_copy_bytes)?) { return Ok(false); }
            let result = self.constructor.step(cx)?;
            if let Some(capture) = result.ready {
                self.capture = Some(capture);
                cx.consume_retained(RetainedCloneProgress { copied_bytes: std::mem::size_of::<Option<SessionCapture>>(), ..Default::default() })?;
            }
            return Ok(false);
        }
        if self.solid.is_none() {
            let demand = self.next_demand(cx.retained_grant().maximum_copy_bytes)?;
            if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
            let [x, y, z] = self.dimensions;
            self.solid = Some(self.capture.as_ref().unwrap().plan_solid_primitive(SolidPrimitive::axis_box(x, y, z))?);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            return Ok(false);
        }
        if self.solid.as_ref().unwrap().topology_ready() { return Ok(true); }
        let grant = cx.retained_grant();
        if !cx.retained_work_can_enter(self.next_demand(grant.maximum_copy_bytes)?) { return Ok(false); }
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_ref().unwrap().step_solid_primitive_topology(self.solid.as_mut().unwrap(), effect))? else { return Ok(false); };
        cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?;
        Ok(self.solid.as_ref().unwrap().topology_ready())
    }
    /// 📤️ Transfers both original owners together only after topology is ready.
    pub fn take(&mut self, capture: &mut Option<SessionCapture>, solid: &mut Option<SolidPublication>, source: &mut Option<BoxSessionSource>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.done || cx.is_cancelled() || capture.is_some() || solid.is_some() || source.is_some() { return Err(ValueError::invariant("box session handoff requires empty original recipients").into()); }
        if !self.solid.as_ref().is_some_and(SolidPublication::topology_ready) { return Ok(false); }
        let demand = self.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        *capture = self.capture.take(); *solid = self.solid.take(); *source = Some(BoxSessionSource { identity: self.identity }); self.done = true; Ok(true)
    }
    /// 🛑 Begins rollback of all unpublished original owners.
    pub fn begin_close(&mut self) { self.closing = true; if self.capture.is_none() { self.constructor.begin_close(); } }
    /// 📏️ Quotes rollback of the next retained original owner.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(solid) = self.solid.as_ref() {
            if !solid.terminal_is_empty() { return self.capture.as_ref().unwrap().solid_primitive_close_demand(solid); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SolidPublication>>(), depth: 1, ..Default::default() });
        }
        if let Some(capture) = self.capture.as_ref() {
            if !capture.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: capture.next_close_copy_byte_demand()?, capacity_bytes: capture.next_close_capacity_byte_demand(body)?, release_bytes: capture.next_close_release_byte_demand()?, depth: capture.next_close_depth_demand()?.max(1) }); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SessionCapture>>(), depth: 1, ..Default::default() });
        }
        if !self.constructor.terminal_is_empty() { return self.constructor.next_demand(body); }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }
    /// 🧹️ Retires one original rollback unit and reports terminal emptiness.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?; self.begin_close();
        if self.terminal_is_empty() { return Ok(true); }
        let grant = cx.retained_grant(); let demand = self.close_demand(grant.maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if self.solid.as_ref().is_some_and(|solid| !solid.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_ref().unwrap().close_solid_primitive(self.solid.as_mut().unwrap(), effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if self.solid.is_some() {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.solid.take(); return Ok(false);
        }
        if self.capture.as_ref().is_some_and(|capture| !capture.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_mut().unwrap().close_step(effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if self.capture.is_some() {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.capture.take(); return Ok(false);
        }
        if !self.constructor.terminal_is_empty() { self.constructor.close_step(cx)?; return Ok(false); }
        if !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?; self.done = true; Ok(true)
    }
    /// ✅ Reports when the construction frame holds no original owners.
    pub fn terminal_is_empty(&self) -> bool { self.done && self.capture.is_none() && self.solid.is_none() && self.constructor.terminal_is_empty() }
}
impl Drop for BoxSessionTopology { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "box session requires original retirement or handoff"); } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
