//! 📤️ Paid segmented output for a bounded resumable STL producer.
use std::mem::size_of;
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::app::ArtifactOutputChunks;

const COPY_STEP: usize = 256;

/// 🔌️ A bounded record producer whose output storage stays with the caller.
pub trait StlByteProducer {
    fn total_bytes(&self) -> u64;
    fn has_output(&self) -> bool;
    fn is_complete(&self) -> bool;
    fn drain(&mut self, output: &mut [u8]) -> usize;
}

/// ⏳️ Whether the sink needs source input, another funded turn or has sealed output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SinkStep { NeedInput, Pending, Progress, Ready }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action { Input, Allocate, Fill, Push, Seal }
impl Action {
    #[cfg(test)]
    fn name(self) -> &'static str { match self { Self::Input => "input", Self::Allocate => "allocate", Self::Fill => "fill", Self::Push => "push", Self::Seal => "seal" } }
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(copy_bytes: usize, capacity_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() } }
fn decision(total: usize, sent: usize, pending: Option<usize>, output: bool, complete: bool) -> Result<Action, ValueError> {
    let staged = pending.unwrap_or(0);
    let target = total.checked_sub(sent).ok_or_else(|| invalid("stl-output-count-overflow"))?.min(ArtifactOutputChunks::CHUNK_BYTES);
    let accumulated = sent.checked_add(staged).filter(|count| *count <= total).ok_or_else(|| invalid("stl-output-count-overflow"))?;
    if staged > target || (output && accumulated == total) || (complete && (output || accumulated != total)) { return Err(invalid("stl-output-producer-incomplete")); }
    if pending.is_some() && (staged == target || (complete && staged != 0)) { return Ok(Action::Push); }
    if complete { return if pending.is_none() { Ok(Action::Seal) } else { Err(invalid("stl-output-empty-page")) }; }
    if !output { return Ok(Action::Input); }
    Ok(if pending.is_none() { Action::Allocate } else { Action::Fill })
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners { chunks: Option<ArtifactOutputChunks>, pending: Option<Vec<u8>> }

/// 🧺️ Operation-bound chunk queue and at most one funded output page.
pub struct StlOutputSink {
    owners: ControlledRetirement<Owners>,
    binding: Option<OriginalSourceBinding>,
    total: usize,
    transferred: bool,
}

impl StlOutputSink {
    fn new(total: u64, limit: usize) -> Result<Self, ValueError> {
        let total = usize::try_from(total).map_err(|_| invalid("stl-output-size-overflow"))?;
        if total == 0 || total > limit || total > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "stl-output-exceeds-budget")); }
        Ok(Self { owners: ControlledRetirement::retain(Owners { chunks: None, pending: None }), binding: None, total, transferred: false })
    }

    /// 📏️ Quotes creation of the fixed sink owner in the caller slot.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>(), 0) }

    /// 🌱️ Admits the exact extent and sink slot under the original Source.
    pub fn begin_original(total: u64, limit: usize, slot: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let requested = usize::try_from(total).map_err(|_| invalid("stl-output-size-overflow"))?;
        if let Some(existing) = slot.as_ref() {
            existing.validate(cx)?;
            if existing.total != requested || requested > limit { return Err(invalid("stl-output-birth-changed").into()); }
            return Ok(true);
        }
        if requested == 0 || requested > limit || requested > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "stl-output-exceeds-budget").into()); }
        let demand = Self::birth_demand();
        if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let mut sink = Self::new(total, limit)?;
        sink.binding = Some(OriginalSourceBinding::borrow(cx));
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        *slot = Some(sink);
        Ok(true)
    }

    fn owner(&self) -> Result<&Owners, ValueError> { self.owners.original().ok_or_else(|| invalid("stl-output-closing")) }
    fn owner_mut(&mut self) -> Result<&mut Owners, ValueError> { self.owners.original_mut().ok_or_else(|| invalid("stl-output-closing")) }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(invalid("stl-output-source-changed")); }
        Ok(())
    }

    /// 📏️ Quotes the next admission, bounded page operation, or seal.
    pub fn next_demand(&self, producer: &impl StlByteProducer) -> Result<RetirementDemand, ValueError> {
        if producer.total_bytes() != self.total as u64 || self.transferred { return Err(invalid("stl-output-producer-changed")); }
        if self.binding.is_none() { return Ok(fixed(size_of::<Option<OriginalSourceBinding>>(), 0)); }
        let owner = self.owner()?;
        let Some(chunks) = &owner.chunks else { return ArtifactOutputChunks::original_birth_demands(self.total); };
        if chunks.is_sealed() { return Ok(Self::take_demand()); }
        let action = decision(self.total, chunks.bytes(), owner.pending.as_ref().map(Vec::len), producer.has_output(), producer.is_complete())?;
        Ok(match action {
            Action::Input => RetirementDemand::default(),
            Action::Allocate => fixed(size_of::<Option<Vec<u8>>>(), (self.total - chunks.bytes()).min(ArtifactOutputChunks::CHUNK_BYTES)),
            Action::Fill => fixed(size_of::<usize>() + 1, 0),
            Action::Push => chunks.next_original_push_demands().unwrap_or_default(),
            Action::Seal => ArtifactOutputChunks::original_seal_demands(),
        })
    }

    /// 🔁️ Whether the queue's next useful step depends on more input.
    pub fn needs_input(&self, producer: &impl StlByteProducer) -> Result<bool, ValueError> {
        if producer.total_bytes() != self.total as u64 || self.transferred { return Err(invalid("stl-output-producer-changed")); }
        let owner = self.owner()?;
        let Some(chunks) = &owner.chunks else { return Ok(false); };
        if chunks.is_sealed() { return Ok(false); }
        let action = decision(self.total, chunks.bytes(), owner.pending.as_ref().map(Vec::len), producer.has_output(), producer.is_complete())?;
        Ok(matches!(action, Action::Input))
    }

    /// ⏭️ Advances at most one Source-funded output step.
    pub fn advance(&mut self, producer: &mut impl StlByteProducer, cx: &mut StepContext<'_>) -> Result<SinkStep, OriginalTurnFailure> {
        self.validate(cx)?;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if cx.is_cancelled() { return Err(invalid("stl-output-cancelled").into()); }
        let demand = self.next_demand(producer)?;
        if self.binding.is_none() {
            if cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(SinkStep::Pending); }
            self.binding = Some(OriginalSourceBinding::borrow(cx));
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(SinkStep::Progress);
        }
        if self.owner()?.chunks.is_none() {
            let total = self.total;
            return Ok(if ArtifactOutputChunks::original_birth_admit(total, &mut self.owner_mut()?.chunks, cx)? { SinkStep::Progress } else { SinkStep::Pending });
        }
        if self.owner()?.chunks.as_ref().unwrap().is_sealed() { return Ok(SinkStep::Ready); }
        let owner = self.owner()?;
        let chunks = owner.chunks.as_ref().unwrap();
        let action = decision(self.total, chunks.bytes(), owner.pending.as_ref().map(Vec::len), producer.has_output(), producer.is_complete())?;
        match action {
            Action::Input => Ok(SinkStep::NeedInput),
            Action::Allocate => {
                if cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(SinkStep::Pending); }
                let target = demand.capacity_bytes;
                let grant = cx.retained_grant();
                let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneProgress, ValueError> {
                    if effect.actual().is_some() { return Err(invalid("stl-output-allocation-marker-occupied")); }
                    if !effect.performed(1)? { return Ok(Default::default()); }
                    *effect.actual() = Some(0);
                    let mut page = Vec::new();
                    page.try_reserve_exact(target).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "stl-output-page-allocation"))?;
                    let actual = page.capacity();
                    *effect.actual() = Some(actual);
                    self.owner_mut()?.pending = Some(page);
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
                    if actual > effect.grant().maximum_capacity_bytes { return Err(invalid("stl-output-allocation-exceeded-grant").with_retained_progress(progress)); }
                    Ok(progress)
                })? else { return Ok(SinkStep::Pending); };
                cx.consume_work(work);
                match result { Ok(progress) => cx.consume_retained(progress)?, Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } }
                Ok(SinkStep::Progress)
            }
            Action::Fill => {
                if cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(SinkStep::Pending); }
                let total = self.total;
                let owner = self.owner_mut()?;
                let sent = owner.chunks.as_ref().unwrap().bytes();
                let target = (total - sent).min(ArtifactOutputChunks::CHUNK_BYTES);
                let page = owner.pending.as_mut().unwrap();
                let capacity = (target - page.len()).min(COPY_STEP).min(cx.retained_grant().maximum_copy_bytes.saturating_sub(size_of::<usize>()));
                if capacity == 0 { return Ok(SinkStep::Pending); }
                let mut scratch = [0u8; COPY_STEP];
                let count = producer.drain(&mut scratch[..capacity]);
                if count == 0 || count > capacity { return Err(invalid("stl-output-producer-refused").into()); }
                page.extend_from_slice(&scratch[..count]);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count + size_of::<usize>(), ..Default::default() })?;
                cx.consume_fuel(1);
                Ok(SinkStep::Progress)
            }
            Action::Push => {
                let owner = self.owner_mut()?;
                Ok(if owner.chunks.as_ref().unwrap().push_original(&mut owner.pending, None, cx)? { SinkStep::Progress } else { SinkStep::Pending })
            }
            Action::Seal => Ok(if self.owner()?.chunks.as_ref().unwrap().seal_original(cx)? { SinkStep::Ready } else { SinkStep::Pending }),
        }
    }

    /// 📏️ Quotes the sealed queue transfer to the caller.
    pub fn take_demand() -> RetirementDemand { fixed(size_of::<Option<ArtifactOutputChunks>>() + size_of::<bool>(), 0) }

    /// 🎁️ Transfers the sealed queue after the caller funds its owner move.
    pub fn take(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ArtifactOutputChunks>, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.transferred || self.owner()?.pending.is_some() || !self.owner()?.chunks.as_ref().is_some_and(ArtifactOutputChunks::is_sealed) { return Err(invalid("stl-output-not-ready").into()); }
        let demand = Self::take_demand();
        if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
        let output = self.owner_mut()?.chunks.take();
        self.transferred = true;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(output)
    }

    /// 📏️ Quotes the next cancellation or retained-owner release.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.owners.terminal_is_empty() { Ok(RetirementDemand::default()) } else { self.owners.next_demand(body) }
    }

    /// 🛑️ Releases any untransferred output and staging page through the same Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.owners.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
    }

    /// 🧹️ Whether all sink-owned pages and queues have retired.
    pub fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
