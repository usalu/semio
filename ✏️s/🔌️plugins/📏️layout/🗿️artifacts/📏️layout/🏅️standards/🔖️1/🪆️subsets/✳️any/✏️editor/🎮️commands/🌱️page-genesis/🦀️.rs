//! 🌱️ A page mutation and genuine Drawing genesis join one original emission.
use std::mem::size_of;
use semio_framework_job::StepContext;
use semio_plugin::Emit;
use semio_s_artifact_layout_layout_editor_commands_2::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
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
    page_index: usize,
    page_address: usize,
    selected_address: usize,
    selected_length: usize,
    qualification: u8,
    offset: usize,
}

impl PageDrawingGenesis {
    /// 📏️ Quotes the two original inputs and their receiving owner.
    pub fn birth_demand() -> RetirementDemand { copy(2 * size_of::<Option<LayoutMutation>>() + 2 * size_of::<Option<ChildEmitPreparation>>() + 2 * size_of::<Option<Self>>()) }
    /// 🎟️ Qualifies the exact selected page and transfers the matching child genesis together.
    pub fn admit(snapshot: &LayoutSnapshot, page_index: usize, selected_page: &str, mutation: &mut Option<LayoutMutation>, child: &mut Option<ChildEmitPreparation>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(invalid("page Drawing group destination is occupied").into()); }
        let page = snapshot.pages.get(page_index).ok_or_else(|| invalid("selected page is absent"))?;
        let Some(LayoutMutation::SetPageBackgroundDrawing(change)) = mutation.as_ref() else { return Err(invalid("page Drawing group requires its parent mutation").into()); };
        if selected_page.is_empty() || change.drawing.is_none() || page.background_drawing.is_some() { return Err(invalid("page Drawing group requires an empty page and a Drawing member").into()); }
        let prefix = child.as_ref().and_then(ChildEmitPreparation::accepted_prefix).ok_or_else(|| invalid("page Drawing group requires its original child preparation"))?;
        if prefix.child_id.is_empty() || prefix.genesis.as_ref().is_none_or(|genesis| genesis.initial_pack.is_empty() || genesis.reference.artifact_id.is_empty()) || child.as_ref().unwrap().retained_operation_count() != 0 || !prefix.ops.is_empty() || !prefix.labels.is_empty() { return Err(invalid("page Drawing group requires an empty typed genesis" ).into()); }
        let binding = OriginalSourceBinding::borrow(cx);
        let page_address = std::ptr::from_ref(page) as usize;
        let selected_address = selected_page.as_ptr() as usize;
        let selected_length = selected_page.len();
        let demand = Self::birth_demand();
        paid(cx, demand, |effect| {
            if !effect.performed(1)? { return Ok(Default::default()); }
            *output = Some(Self { binding: Some(binding), mutation: mutation.take(), child: child.take(), emit: Some(Emit::default()), page_index, page_address, selected_address, selected_length, qualification: 0, offset: 0 });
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
        if self.qualification < 12 { return Ok(copy(64)); }
        if self.mutation.is_some() && emit.artifact_mutations.capacity() == 0 { return Ok(RetirementDemand { capacity_bytes: size_of::<LayoutMutation>(), ..copy(size_of::<Vec<LayoutMutation>>()) }); }
        if self.mutation.is_some() { return Ok(copy(2 * size_of::<Option<LayoutMutation>>())); }
        if self.child.is_some() && emit.child_preparations.capacity() == 0 { return Ok(RetirementDemand { capacity_bytes: 4 * size_of::<ChildEmitPreparation>(), ..copy(size_of::<std::collections::VecDeque<ChildEmitPreparation>>()) }); }
        if self.child.is_some() { return Ok(copy(2 * size_of::<Option<ChildEmitPreparation>>())); }
        Ok(copy(2 * size_of::<Option<Emit<LayoutMutation, LayoutConfigMutation>>>()))
    }
    /// ⏩️ Moves one funded owner into the shared parent-and-child emission.
    pub fn advance(&mut self, snapshot: &LayoutSnapshot, selected_page: &str, output: &mut Option<Emit<LayoutMutation, LayoutConfigMutation>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if output.is_some() { return Err(invalid("page Drawing emission destination is occupied").into()); }
        let page = snapshot.pages.get(self.page_index).ok_or_else(|| invalid("selected page disappeared"))?;
        if std::ptr::from_ref(page) as usize != self.page_address || selected_page.as_ptr() as usize != self.selected_address || selected_page.len() != self.selected_length { return Err(invalid("page Drawing qualification changed its original source").into()); }
        let demand = self.next_demand()?;
        paid(cx, demand, |effect| {
            if self.qualification < 12 {
                let Some(LayoutMutation::SetPageBackgroundDrawing(change)) = self.mutation.as_ref() else { return Err(invalid("page Drawing mutation disappeared")); };
                let member = change.drawing.as_ref().ok_or_else(|| invalid("page Drawing member disappeared"))?;
                let prefix = self.child.as_ref().and_then(ChildEmitPreparation::accepted_prefix).ok_or_else(|| invalid("page Drawing child disappeared"))?;
                let genesis = prefix.genesis.as_ref().ok_or_else(|| invalid("page Drawing genesis disappeared"))?;
                let (left, right): (&[u8], &[u8]) = match self.qualification {
                    0 => (page.id.as_bytes(), selected_page.as_bytes()),
                    1 => (change.page_id.as_bytes(), selected_page.as_bytes()),
                    2 => (prefix.owner.as_bytes(), b""),
                    3 => (prefix.slot.as_bytes(), b"pages"),
                    4 => (prefix.child_id.as_bytes(), member.handle.child_id.as_bytes()),
                    5 => (genesis.reference.artifact_id.as_bytes(), member.handle.target.artifact_id.as_bytes()),
                    6 => (genesis.reference.dialect.artifact_kind.as_bytes(), member.handle.target.dialect.artifact_kind.as_bytes()),
                    7 => (genesis.reference.dialect.standard.as_bytes(), member.handle.target.dialect.standard.as_bytes()),
                    8 => (genesis.reference.dialect.subset.as_bytes(), member.handle.target.dialect.subset.as_bytes()),
                    9 => (genesis.reference.dialect.artifact_kind.as_bytes(), b"s.draw.drawing"),
                    10 => (genesis.reference.dialect.standard.as_bytes(), b"1"),
                    _ => (genesis.reference.dialect.subset.as_bytes(), b"*"),
                };
                let count = left.len().saturating_sub(self.offset).min(8);
                if !effect.performed((count + 1) as u64)? { return Ok(Default::default()); }
                if left.len() != right.len() || self.offset > left.len() || left[self.offset..self.offset + count] != right[self.offset..self.offset + count] { return Err(invalid("page Drawing genesis does not match the selected page and member")); }
                self.offset += count;
                if self.offset == left.len() { self.qualification += 1; self.offset = 0; }
                return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * count + size_of::<u8>() + size_of::<usize>(), ..Default::default() });
            }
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
