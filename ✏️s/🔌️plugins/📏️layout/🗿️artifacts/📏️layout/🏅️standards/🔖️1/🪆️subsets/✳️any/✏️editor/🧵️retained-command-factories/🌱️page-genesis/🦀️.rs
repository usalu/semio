//! 🌱️ A page mutation and genuine Drawing genesis join one original emission.
use super::*;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::app::ChildEmitPreparation;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn copy(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn paid(cx: &mut StepContext<'_>, demand: RetirementDemand, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> Result<bool, OriginalTurnFailure> {
    if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| run(effect))? else { return Ok(false); };
    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
    let progress = match &result { Ok(progress) => *progress, Err(error) => error.retained_progress() };
    cx.consume_retained(progress)?;
    result?;
    Ok(progress.copied_items != 0)
}

/// 🪆️ Retains both original mutation and child until the combined group takes ownership.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct PageDrawingGenesis {
    binding: Option<OriginalSourceBinding>,
    mutation: Option<LayoutMutation>,
    child: Option<ChildEmitPreparation>,
    emit: Option<Emit<LayoutMutation, LayoutConfigMutation>>,
}

impl PageDrawingGenesis {
    /// 📏️ Quotes the two original inputs and their receiving owner.
    pub fn birth_demand() -> RetirementDemand { copy(2 * size_of::<Option<LayoutMutation>>() + 2 * size_of::<Option<ChildEmitPreparation>>() + 2 * size_of::<Option<Self>>()) }
    /// 🎟️ Qualifies the exact selected page and transfers the matching child genesis together.
    pub fn admit(snapshot: &LayoutSnapshot, page_index: usize, selected_page: &str, mutation: &mut Option<LayoutMutation>, child: &mut Option<ChildEmitPreparation>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(invalid("page Drawing group destination is occupied").into()); }
        let page = snapshot.pages.get(page_index).ok_or_else(|| invalid("selected page is absent"))?;
        let Some(LayoutMutation::SetPageBackgroundDrawing(change)) = mutation.as_ref() else { return Err(invalid("page Drawing group requires its parent mutation").into()); };
        let member = change.drawing.as_ref().ok_or_else(|| invalid("page Drawing group requires a Drawing member"))?;
        let prefix = child.as_ref().and_then(ChildEmitPreparation::accepted_prefix).ok_or_else(|| invalid("page Drawing group requires its original child preparation"))?;
        let genesis = prefix.genesis.as_ref().ok_or_else(|| invalid("page Drawing group requires child genesis"))?;
        let length = selected_page.len().checked_add(page.id.len()).and_then(|n| n.checked_add(change.page_id.len())).and_then(|n| n.checked_add(prefix.child_id.len())).and_then(|n| n.checked_add(member.handle.child_id.len())).and_then(|n| n.checked_add(genesis.reference.artifact_id.len())).and_then(|n| n.checked_add(member.handle.target.artifact_id.len())).and_then(|n| n.checked_add(genesis.reference.dialect.artifact_kind.len())).and_then(|n| n.checked_add(genesis.reference.dialect.standard.len())).and_then(|n| n.checked_add(genesis.reference.dialect.subset.len())).and_then(|n| n.checked_add(member.handle.target.dialect.artifact_kind.len())).and_then(|n| n.checked_add(member.handle.target.dialect.standard.len())).and_then(|n| n.checked_add(member.handle.target.dialect.subset.len())).ok_or_else(|| invalid("page Drawing qualification extent overflow"))?;
        let work = u64::try_from(length).unwrap_or(u64::MAX).saturating_add(1);
        if cx.fuel_remaining() < work { return Ok(false); }
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::birth_demand();
        paid(cx, demand, |effect| {
            if !effect.performed(work)? { return Ok(Default::default()); }
            let matches = {
                let Some(LayoutMutation::SetPageBackgroundDrawing(change)) = mutation.as_ref() else { return Err(invalid("page Drawing mutation disappeared")); };
                let member = change.drawing.as_ref().ok_or_else(|| invalid("page Drawing member disappeared"))?;
                let prefix = child.as_ref().and_then(ChildEmitPreparation::accepted_prefix).ok_or_else(|| invalid("page Drawing child disappeared"))?;
                let genesis = prefix.genesis.as_ref().ok_or_else(|| invalid("page Drawing genesis disappeared"))?;
                page.id == selected_page && change.page_id == selected_page && page.background_drawing.is_none() && prefix.owner.is_empty() && prefix.slot == "pages" && prefix.child_id == member.handle.child_id && genesis.reference == member.handle.target && !genesis.initial_pack.is_empty() && prefix.ops.is_empty() && prefix.labels.is_empty()
            };
            if !matches { return Err(invalid("page Drawing genesis does not match the empty selected page and member")); }
            *output = Some(Self { binding: Some(binding), mutation: mutation.take(), child: child.take(), emit: Some(Emit::default()) });
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.binding.is_none_or(|binding| !binding.matches(cx)) || self.emit.is_none() { return Err(invalid("page Drawing group changed its original source")); }
        Ok(())
    }
    /// 📏️ Quotes one real vector reservation, owner move or final handoff.
    pub fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
        let emit = self.emit.as_ref().ok_or_else(|| invalid("page Drawing group is spent"))?;
        if self.mutation.is_some() && emit.artifact_mutations.capacity() == 0 { return Ok(RetirementDemand { capacity_bytes: size_of::<LayoutMutation>(), ..copy(size_of::<Vec<LayoutMutation>>()) }); }
        if self.mutation.is_some() { return Ok(copy(2 * size_of::<Option<LayoutMutation>>())); }
        if self.child.is_some() && emit.child_preparations.capacity() == 0 { return Ok(RetirementDemand { capacity_bytes: 4 * size_of::<ChildEmitPreparation>(), ..copy(size_of::<std::collections::VecDeque<ChildEmitPreparation>>()) }); }
        if self.child.is_some() { return Ok(copy(2 * size_of::<Option<ChildEmitPreparation>>())); }
        Ok(copy(2 * size_of::<Option<Emit<LayoutMutation, LayoutConfigMutation>>>()))
    }
    /// ⏩️ Moves one funded owner into the shared parent-and-child emission.
    pub fn advance(&mut self, output: &mut Option<Emit<LayoutMutation, LayoutConfigMutation>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if output.is_some() { return Err(invalid("page Drawing emission destination is occupied").into()); }
        let demand = self.next_demand()?;
        paid(cx, demand, |effect| {
            if !effect.performed(1)? { return Ok(Default::default()); }
            let emit = self.emit.as_mut().unwrap();
            let mut retained_capacity_bytes = 0;
            if self.mutation.is_some() && emit.artifact_mutations.capacity() == 0 {
                emit.artifact_mutations.try_reserve_exact(1).map_err(|_| invalid("page Drawing mutation reservation failed"))?;
                retained_capacity_bytes = emit.artifact_mutations.capacity() * size_of::<LayoutMutation>();
            } else if self.mutation.is_some() { emit.artifact_mutations.push(self.mutation.take().unwrap()); }
            else if self.child.is_some() && emit.child_preparations.capacity() == 0 {
                emit.child_preparations.try_reserve_exact(1).map_err(|_| invalid("page Drawing child reservation failed"))?;
                retained_capacity_bytes = emit.child_preparations.capacity() * size_of::<ChildEmitPreparation>();
            } else if self.child.is_some() { emit.child_preparations.push_back(self.child.take().unwrap()); }
            else { *output = self.emit.take(); self.binding = None; }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, ..Default::default() };
            if !progress.fits(effect.grant()) { return Err(invalid("page Drawing group exceeded its allocation grant").with_retained_progress(progress)); }
            Ok(progress)
        })?;
        Ok(output.is_some())
    }
}
