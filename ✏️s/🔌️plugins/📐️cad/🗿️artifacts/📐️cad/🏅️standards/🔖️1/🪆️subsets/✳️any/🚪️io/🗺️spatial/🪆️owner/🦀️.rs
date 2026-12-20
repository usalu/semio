//! 🪆️ Paid construction of exact member ownership from original parent and key fields.
use super::{reference::SpatialArtifactRefPreparation, text_copy::SpatialTextCopy};
use semio_framework_artifact_reference::ArtifactRef;
use semio_framework_job::{close_original_effect_step, close_original_retained_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::NativeAllocationIdentity, retirement::controlled::ControlledRetirement};
use semio_os_kernel::OwnerRef;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn metadata(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
fn seal(parent: &ArtifactRef, slot: &str, child: &str) -> [(usize, usize); 6] {
    [parent.artifact_id.as_str(), parent.dialect.artifact_kind.as_str(), parent.dialect.standard.as_str(), parent.dialect.subset.as_str(), slot, child].map(|text| (text.as_ptr() as usize, text.len()))
}

/// 🧳️ Holds each partial ownership field until its exact OwnerRef transfers or retires.
pub struct SpatialOwnerRefPreparation {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    source: [(usize, usize); 6],
    parent_stage: Option<SpatialArtifactRefPreparation>,
    text_stage: Option<SpatialTextCopy>,
    parent: Option<ArtifactRef>,
    slot: Option<String>,
    child: Option<String>,
    retiring_parent: Option<ControlledRetirement<ArtifactRef>>,
    retiring_text: Option<ControlledRetirement<String>>,
    phase: usize,
    transferred: bool,
    closing: bool,
}

impl SpatialOwnerRefPreparation {
    /// 🪫️ Reports whether all retained owner fields have returned.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.parent_stage.is_none() && self.text_stage.is_none() && self.parent.is_none() && self.slot.is_none() && self.child.is_none() && self.retiring_parent.is_none() && self.retiring_text.is_none() }
    /// 🌱️ Binds the exact original parent and ownership key without allocating or storing borrows.
    pub fn new(parent: &ArtifactRef, slot: &str, child: &str, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        if slot.is_empty() || child.is_empty() { return Err(invalid("spatial owner requires nonempty slot and child ID").into()); }
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial owner requires its original decoder"))?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, source: seal(parent, slot, child), parent_stage: None, text_stage: None, parent: None, slot: None, child: None, retiring_parent: None, retiring_text: None, phase: 0, transferred: false, closing: false })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) { return Err(invalid("spatial owner changed its original source or decoder").into()); } Ok(())
    }

    /// ⏯️ Copies one bounded ownership field or transfers the complete owner.
    pub fn advance(&mut self, parent: &ArtifactRef, slot: &str, child: &str, output: &mut Option<OwnerRef>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.source != seal(parent, slot, child) || self.closing || self.transferred || output.is_some() { return Err(invalid("spatial owner changed its identity or destination").into()); }
        if self.phase == 3 {
            let progress = metadata(std::mem::size_of::<OwnerRef>() + std::mem::size_of::<Option<ArtifactRef>>() + 2 * std::mem::size_of::<Option<String>>() + 1);
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            *output = Some(OwnerRef { parent: self.parent.take().expect("copied owner parent"), slot: self.slot.take().expect("copied owner slot"), child_id: self.child.take().expect("copied owner child") });
            self.transferred = true; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(true);
        }
        if self.phase == 0 {
            if self.parent_stage.is_none() {
                let progress = metadata(std::mem::size_of::<Option<SpatialArtifactRefPreparation>>());
                if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
                self.parent_stage = Some(SpatialArtifactRefPreparation::new_borrowed(parent, cx)?); cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
            }
            let stage = self.parent_stage.as_mut().expect("owner parent stage admitted");
            if self.parent.is_none() { stage.advance_borrowed(parent, &mut self.parent, cx)?; return Ok(false); }
            if !stage.close_step(cx)? { return Ok(false); }
            let progress = metadata(std::mem::size_of::<Option<SpatialArtifactRefPreparation>>() + std::mem::size_of::<usize>());
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.parent_stage = None; self.phase = 1; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        let source = if self.phase == 1 { slot } else { child };
        if self.text_stage.is_none() {
            let progress = metadata(std::mem::size_of::<Option<SpatialTextCopy>>());
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.text_stage = Some(SpatialTextCopy::new(source, cx)?); cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        let stage = self.text_stage.as_mut().expect("owner text stage admitted");
        let field = if self.phase == 1 { &mut self.slot } else { &mut self.child };
        if field.is_none() { stage.advance(source, field, cx)?; return Ok(false); }
        if !stage.close_step(cx)? { return Ok(false); }
        let progress = metadata(std::mem::size_of::<Option<SpatialTextCopy>>() + std::mem::size_of::<usize>());
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        self.text_stage = None; self.phase += 1; cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(false)
    }

    /// ♻️ Closes every partial reference and text owner under the original retirement context.
    /// 📏️ Quotes the selected parent or text retirement action.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        use super::member_entry::{fixed, retire_demands};
        if !self.closing { return Ok(fixed(1)); }
        if let Some(stage) = self.parent_stage.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialArtifactRefPreparation>>())) } else { stage.close_demands(body) }; }
        if let Some(stage) = self.text_stage.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialTextCopy>>())) } else { stage.close_demands(body) }; }
        if self.retiring_parent.is_some() { return retire_demands(&self.parent, &self.retiring_parent, body); }
        if self.retiring_text.is_some() { return retire_demands(&self.slot, &self.retiring_text, body); }
        if self.parent.is_some() { return retire_demands(&self.parent, &self.retiring_parent, body); }
        if self.slot.is_some() { return retire_demands(&self.slot, &self.retiring_text, body); }
        if self.child.is_some() { return retire_demands(&self.child, &self.retiring_text, body); }
        Ok(Default::default())
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing {
            let progress = metadata(1); if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.closing = true; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        if let Some(stage) = self.parent_stage.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<SpatialArtifactRefPreparation>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.parent_stage = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if let Some(stage) = self.text_stage.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<SpatialTextCopy>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.text_stage = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if let Some(owner) = self.retiring_parent.as_mut() {
            if !owner.terminal_is_empty() { let demand = owner.next_demand(cx.retained_grant().maximum_copy_bytes)?; close_original_effect_step(cx, demand, |effect| owner.step(effect.grant().maximum_copy_bytes, effect))?; return Ok(false); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ControlledRetirement<ArtifactRef>>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.retiring_parent = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if let Some(owner) = self.retiring_text.as_mut() {
            if !owner.terminal_is_empty() { let demand = owner.next_demand(cx.retained_grant().maximum_copy_bytes)?; close_original_effect_step(cx, demand, |effect| owner.step(effect.grant().maximum_copy_bytes, effect))?; return Ok(false); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ControlledRetirement<String>>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.retiring_text = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if self.parent.is_some() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ArtifactRef>>() + std::mem::size_of::<Option<ControlledRetirement<ArtifactRef>>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.retiring_parent = Some(ControlledRetirement::retain(self.parent.take().expect("owner parent checked"))); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if self.slot.is_some() || self.child.is_some() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<ControlledRetirement<String>>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { let value = self.slot.take().or_else(|| self.child.take()).expect("owner text checked"); self.retiring_text = Some(ControlledRetirement::retain(value)); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        Ok(true)
    }
}

impl Drop for SpatialOwnerRefPreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.parent_stage.is_none() && self.text_stage.is_none() && self.parent.is_none() && self.slot.is_none() && self.child.is_none() && self.retiring_parent.is_none() && self.retiring_text.is_none()), "spatial owner requires funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
