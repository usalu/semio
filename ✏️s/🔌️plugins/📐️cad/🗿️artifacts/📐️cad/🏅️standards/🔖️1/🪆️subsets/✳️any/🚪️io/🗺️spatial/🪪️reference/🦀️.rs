//! 🪪️ Paid construction of exact owned artifact references from retained identity text.
use super::text_copy::SpatialTextCopy;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef, Dialect};
use semio_framework_job::{close_original_effect_step, close_original_retained_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::NativeAllocationIdentity, retirement::controlled::ControlledRetirement};

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn metadata(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }

/// 🧳️ Holds each partial identity String until one exact ArtifactRef is transferred or retired.
pub struct SpatialArtifactRefPreparation {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    source: [(usize, usize); 4],
    dialect: Option<Dialect>,
    fields: [Option<String>; 4],
    current: Option<SpatialTextCopy>,
    retiring: Option<ControlledRetirement<String>>,
    phase: usize,
    transferred: bool,
    closing: bool,
}

impl SpatialArtifactRefPreparation {
    /// 🪫️ Reports whether all retained identity fields have returned.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.current.is_none() && self.retiring.is_none() && self.fields.iter().all(Option::is_none) }
    /// 🌱️ Binds the original ID, declared static dialect and receiving authority without allocation.
    pub fn new(id: &str, dialect: Dialect, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        Self::new_fields([id, dialect.artifact_kind, dialect.standard.0, dialect.subset.0], Some(dialect), cx)
    }

    /// 🌿️ Binds all four fields of a borrowed, dynamically owned original reference.
    pub fn new_borrowed(reference: &ArtifactRef, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        Self::new_fields([&reference.artifact_id, &reference.dialect.artifact_kind, &reference.dialect.standard, &reference.dialect.subset], None, cx)
    }

    fn new_fields(fields: [&str; 4], dialect: Option<Dialect>, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        if fields.iter().any(|field| field.is_empty()) { return Err(invalid("spatial reference requires nonempty identity fields").into()); }
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial reference requires its original decoder"))?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, source: fields.map(|field| (field.as_ptr() as usize, field.len())), dialect, fields: [None, None, None, None], current: None, retiring: None, phase: 0, transferred: false, closing: false })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) { return Err(invalid("spatial reference changed its original source or decoder").into()); }
        Ok(())
    }

    /// ⏯️ Copies one bounded field prefix or transfers the complete owned reference.
    pub fn advance(&mut self, id: &str, output: &mut Option<ArtifactRef>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let dialect = self.dialect.ok_or_else(|| invalid("spatial reference requires its original borrowed dialect"))?;
        self.advance_fields([id, dialect.artifact_kind, dialect.standard.0, dialect.subset.0], output, cx)
    }

    /// 🌿️ Copies from the same borrowed dynamic reference selected at construction.
    pub fn advance_borrowed(&mut self, reference: &ArtifactRef, output: &mut Option<ArtifactRef>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.dialect.is_some() { return Err(invalid("spatial reference requires its original static dialect").into()); }
        self.advance_fields([&reference.artifact_id, &reference.dialect.artifact_kind, &reference.dialect.standard, &reference.dialect.subset], output, cx)
    }

    fn advance_fields(&mut self, source: [&str; 4], output: &mut Option<ArtifactRef>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.source != source.map(|field| (field.as_ptr() as usize, field.len())) || self.closing || self.transferred || output.is_some() { return Err(invalid("spatial reference changed its original identity or destination").into()); }
        if self.phase == 4 {
            let progress = metadata(std::mem::size_of::<ArtifactRef>() + 4 * std::mem::size_of::<Option<String>>() + 1);
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            *output = Some(ArtifactRef { artifact_id: self.fields[0].take().expect("copied spatial reference ID"), dialect: ArtifactDialect { artifact_kind: self.fields[1].take().expect("copied artifact kind"), standard: self.fields[2].take().expect("copied standard"), subset: self.fields[3].take().expect("copied subset") } });
            self.transferred = true; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(true);
        }
        let source = source[self.phase];
        if self.current.is_none() {
            let progress = metadata(std::mem::size_of::<Option<SpatialTextCopy>>());
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.current = Some(SpatialTextCopy::new(source, cx)?); cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        let current = self.current.as_mut().expect("spatial reference text owner admitted");
        if self.fields[self.phase].is_none() { current.advance(source, &mut self.fields[self.phase], cx)?; return Ok(false); }
        if !current.close_step(cx)? { return Ok(false); }
        let progress = metadata(std::mem::size_of::<Option<SpatialTextCopy>>() + std::mem::size_of::<usize>());
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        self.current = None; self.phase += 1; cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(false)
    }

    /// ♻️ Closes the text cursor and every partially copied identity under original retirement.
    /// 📏️ Quotes the selected text or retained identity field close.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        use super::member_entry::{fixed, retire_demands};
        if !self.closing { return Ok(fixed(1)); }
        if let Some(stage) = self.current.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialTextCopy>>())) } else { stage.close_demands(body) }; }
        if self.retiring.is_some() { return retire_demands(&None, &self.retiring, body); }
        if let Some(value) = self.fields.iter().find(|field| field.is_some()) { return retire_demands(value, &self.retiring, body); }
        Ok(Default::default())
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing {
            let progress = metadata(1); if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.closing = true; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        if let Some(current) = self.current.as_mut() {
            if !current.terminal_is_empty() { current.close_step(cx)?; return Ok(false); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<SpatialTextCopy>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.current = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if let Some(owner) = self.retiring.as_mut() {
            if !owner.terminal_is_empty() { let demand = owner.next_demand(cx.retained_grant().maximum_copy_bytes)?; close_original_effect_step(cx, demand, |effect| owner.step(effect.grant().maximum_copy_bytes, effect))?; return Ok(false); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ControlledRetirement<String>>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.retiring = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        if let Some(index) = self.fields.iter().position(Option::is_some) {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<ControlledRetirement<String>>>(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { self.retiring = Some(ControlledRetirement::retain(self.fields[index].take().expect("spatial identity field checked"))); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
        }
        Ok(true)
    }
}

impl Drop for SpatialArtifactRefPreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.current.is_none() && self.retiring.is_none() && self.fields.iter().all(Option::is_none)), "spatial reference requires funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
