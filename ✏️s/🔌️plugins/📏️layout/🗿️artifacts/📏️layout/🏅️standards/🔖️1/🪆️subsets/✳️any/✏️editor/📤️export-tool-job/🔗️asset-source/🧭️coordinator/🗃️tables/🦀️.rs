//! 🗃️ Funded original backing for Package link and ZIP-entry tables.
use super::*;
use semio_framework_value::retained_clone::{OriginalEffectReply, RetainedCloneStep};
use semio_framework_value_native_array_backing::NativeArrayBacking;
use std::mem::ManuallyDrop;

type Links<const N: usize> = NativeArrayBacking<Option<usize>, N>;
type Entries<const N: usize> = NativeArrayBacking<Option<AssetEntry>, N>;

#[derive(Clone, Copy)]
enum Action { Bind, ReserveLinks, FillLinks, PublishLinks, ReserveEntries, FillEntries, PublishEntries, StartClose, InspectLink, DropLinks, PopLinks, ReleaseLinks, InspectEntry, DropEntries, PopEntries, ReleaseEntries, Unbind, Done }

/// 🧺️ Allocates and initializes one table element per original Work turn.
/// A coordinator must close and release its table borrows before this owner can retire.
pub struct PackageAssetTables<const N: usize> {
    binding: Option<OriginalSourceBinding>,
    turn: Option<semio_framework_job::OriginalSourceTurnIdentity>,
    links: Links<N>,
    entries: Entries<N>,
    published_links: ManuallyDrop<Option<Box<[Option<usize>; N]>>>,
    published_entries: ManuallyDrop<Option<Box<[Option<AssetEntry>; N]>>>,
    checked_links: usize,
    checked_entries: usize,
    closing: bool,
}

impl<const N: usize> PackageAssetTables<N> {
    /// 🌱️ An empty seed owns no backing allocation.
    pub fn new() -> Result<Self, ValueError> {
        if N > MAX_LAYOUT_EXPORT_LINKS { return Err(ValueError::invariant("package asset table exceeds the link bound")); }
        Ok(Self { binding: None, turn: None, links: Links::new(), entries: Entries::new(), published_links: ManuallyDrop::new(None), published_entries: ManuallyDrop::new(None), checked_links: 0, checked_entries: 0, closing: false })
    }
    /// ✅️ Both original allocations have been initialized and published.
    pub fn ready(&self) -> bool { !self.closing && self.published_links.is_some() && self.published_entries.is_some() }
    /// 🏁️ No table, source binding or partial allocation remains.
    pub fn terminal_is_empty(&self) -> bool { self.binding.is_none() && self.turn.is_none() && self.links.terminal_is_empty() && self.entries.terminal_is_empty() && self.published_links.is_none() && self.published_entries.is_none() }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.binding.is_some_and(|binding| !binding.matches(cx) || self.turn != cx.original_source_turn_identity()) { return Err(ValueError::invariant("package asset table source changed")); }
        Ok(())
    }
    fn action(&self) -> Action {
        if self.binding.is_none() { return Action::Bind; }
        if !self.closing {
            if self.published_links.is_none() { if !self.links.reserved() { return Action::ReserveLinks; } if self.links.initialized() < N { return Action::FillLinks; } return Action::PublishLinks; }
            if self.published_entries.is_none() { if !self.entries.reserved() { return Action::ReserveEntries; } if self.entries.initialized() < N { return Action::FillEntries; } return Action::PublishEntries; }
            return Action::Done;
        }
        if self.published_links.is_some() { if self.checked_links < N { return Action::InspectLink; } return Action::DropLinks; }
        if self.links.reserved() { if self.links.initialized() > 0 { return Action::PopLinks; } return Action::ReleaseLinks; }
        if self.published_entries.is_some() { if self.checked_entries < N { return Action::InspectEntry; } return Action::DropEntries; }
        if self.entries.reserved() { if self.entries.initialized() > 0 { return Action::PopEntries; } return Action::ReleaseEntries; }
        Action::Unbind
    }
    /// 📏️ Quotes the next admission or retirement step without touching a table element.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        let demand = match self.action() {
            Action::Bind => RetirementDemand { copy_bytes: size_of::<Option<OriginalSourceBinding>>() * 2 + size_of::<Option<semio_framework_job::OriginalSourceTurnIdentity>>() * 2, depth: 1, ..Default::default() },
            Action::ReserveLinks => Links::<N>::reserve_demand()?, Action::FillLinks | Action::PopLinks => Links::<N>::element_demand()?, Action::PublishLinks => self.links.publication_demand()?, Action::ReleaseLinks => self.links.release_demand()?,
            Action::ReserveEntries => Entries::<N>::reserve_demand()?, Action::FillEntries | Action::PopEntries => Entries::<N>::element_demand()?, Action::PublishEntries => self.entries.publication_demand()?, Action::ReleaseEntries => self.entries.release_demand()?,
            Action::InspectLink => RetirementDemand { copy_bytes: size_of::<Option<usize>>() + size_of::<usize>() * 2, depth: 1, ..Default::default() },
            Action::InspectEntry => RetirementDemand { copy_bytes: size_of::<Option<AssetEntry>>() + size_of::<usize>() * 2, depth: 1, ..Default::default() },
            Action::DropLinks => RetirementDemand { copy_bytes: size_of::<Option<Box<[Option<usize>; N]>>>() * 2, release_bytes: size_of::<[Option<usize>; N]>(), depth: 1, ..Default::default() },
            Action::DropEntries => RetirementDemand { copy_bytes: size_of::<Option<Box<[Option<AssetEntry>; N]>>>() * 2, release_bytes: size_of::<[Option<AssetEntry>; N]>(), depth: 1, ..Default::default() },
            Action::Unbind => RetirementDemand { copy_bytes: size_of::<Option<OriginalSourceBinding>>() * 2 + size_of::<Option<semio_framework_job::OriginalSourceTurnIdentity>>() * 2, depth: 1, ..Default::default() },
            Action::StartClose => RetirementDemand { copy_bytes: size_of::<bool>() * 2, depth: 1, ..Default::default() },
            Action::Done => RetirementDemand::default(),
        };
        Ok(demand)
    }
    /// 📏️ Quotes the next retirement turn, including the initial close transition.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(RetirementDemand::default()); }
        if !self.closing { return Ok(RetirementDemand { copy_bytes: size_of::<bool>() * 2, depth: 1, ..Default::default() }); }
        self.demand()
    }
    /// 🛶️ Advances one original allocation or initialized slot.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing { return Err(ValueError::invariant("package asset table is closing").into()); }
        if self.ready() { return Ok(true); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        self.step(cx, self.action())?;
        Ok(self.ready())
    }
    #[cfg(test)]
    fn tables_mut(&mut self, cx: &StepContext<'_>) -> Result<(&mut [Option<usize>], &mut [Option<AssetEntry>]), ValueError> {
        self.validate(cx)?;
        if !self.ready() || cx.is_cancelled() || cx.should_yield() { return Err(ValueError::invariant("package asset tables are not ready")); }
        Ok((self.published_links.as_mut().unwrap().as_mut_slice(), self.published_entries.as_mut().unwrap().as_mut_slice()))
    }
    pub(super) fn link(&self, index: usize) -> Option<usize> { self.published_links.as_ref()?.get(index).copied().flatten() }
    pub(super) fn entry(&self, index: usize) -> Option<AssetEntry> { self.published_entries.as_ref()?.get(index).copied().flatten() }
    pub(super) fn link_slot(&mut self, index: usize) -> Option<&mut Option<usize>> { self.published_links.as_mut()?.get_mut(index) }
    pub(super) fn entry_slot(&mut self, index: usize) -> Option<&mut Option<AssetEntry>> { self.published_entries.as_mut()?.get_mut(index) }
    /// ♻️ Returns one partial or published allocation step under original retirement.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.terminal_is_empty() { return Ok(true); }
        if cx.retirement_should_yield() { return Ok(false); }
        let action = if self.closing { self.action() } else { Action::StartClose };
        self.step(cx, action)?;
        Ok(self.terminal_is_empty())
    }
    fn step(&mut self, cx: &mut StepContext<'_>, action: Action) -> Result<(), OriginalTurnFailure> {
        let demand = if matches!(action, Action::StartClose) { RetirementDemand { copy_bytes: size_of::<bool>() * 2, depth: 1, ..Default::default() } } else { self.demand()? };
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() == 0 { return Ok(()); }
        let binding = OriginalSourceBinding::borrow(cx);
        let turn = cx.original_source_turn_identity().ok_or_else(|| ValueError::invariant("package asset tables require original Source turn"))?;
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
            let mut answer = None;
            match action {
                Action::ReserveLinks => { let complete = self.links.reserve_into(effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::FillLinks => { let mut input = Some(None); let complete = self.links.push_from(&mut input, effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::PublishLinks => { let complete = self.links.publish_into(&mut self.published_links, effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::ReserveEntries => { let complete = self.entries.reserve_into(effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::FillEntries => { let mut input = Some(None); let complete = self.entries.push_from(&mut input, effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::PublishEntries => { let complete = self.entries.publish_into(&mut self.published_entries, effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::PopLinks => { let mut output = None; let complete = self.links.pop_into(&mut output, effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); if output.flatten().is_some() { let progress = answer.as_ref().and_then(|result| result.as_ref().ok()).map_or(Default::default(), |step| step.progress()); return Err(ValueError::invariant("partial link table was not empty").with_retained_progress(progress)); } },
                Action::ReleaseLinks => { let complete = self.links.release_into(effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::PopEntries => { let mut output = None; let complete = self.entries.pop_into(&mut output, effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); if output.flatten().is_some() { let progress = answer.as_ref().and_then(|result| result.as_ref().ok()).map_or(Default::default(), |step| step.progress()); return Err(ValueError::invariant("partial entry table was not empty").with_retained_progress(progress)); } },
                Action::ReleaseEntries => { let complete = self.entries.release_into(effect, OriginalEffectReply::borrow(&mut answer)?)?; drop(complete); },
                Action::Done => return Ok(RetainedCloneStep::Complete(Default::default())),
                action => {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
                    match action {
                        Action::Bind => { self.binding = Some(binding); self.turn = Some(turn); },
                        Action::StartClose => self.closing = true,
                        Action::InspectLink => { if self.published_links.as_ref().unwrap()[self.checked_links].is_some() { return Err(ValueError::invariant("package link table remains occupied").with_retained_progress(progress)); } self.checked_links += 1; },
                        Action::InspectEntry => { if self.published_entries.as_ref().unwrap()[self.checked_entries].is_some() { return Err(ValueError::invariant("package entry table remains occupied").with_retained_progress(progress)); } self.checked_entries += 1; },
                        Action::DropLinks => { drop(self.published_links.take()); },
                        Action::DropEntries => { drop(self.published_entries.take()); },
                        Action::Unbind => { self.binding = None; self.turn = None; },
                        _ => return Err(ValueError::invariant("invalid package table action").with_retained_progress(progress)),
                    }
                    return Ok(RetainedCloneStep::Progress(progress));
                },
            }
            answer.ok_or_else(|| ValueError::invariant("package table action lost its original reply"))?
        })? else { return Ok(()) };
        cx.consume_work(work);
        let progress = match &result { Ok(step) => step.progress(), Err(error) => error.retained_progress() };
        cx.consume_retained(progress)?;
        result?;
        Ok(())
    }
}

impl<const N: usize> Drop for PackageAssetTables<N> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "package asset table retains original backing");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.published_links); ManuallyDrop::drop(&mut self.published_entries); } }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
