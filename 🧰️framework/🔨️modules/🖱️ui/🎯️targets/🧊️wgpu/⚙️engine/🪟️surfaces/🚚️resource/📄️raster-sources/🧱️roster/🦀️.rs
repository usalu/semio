//! 🧱️ Funded custody for one mounted raster source parser.
use super::{invalid, JsonError, JsonReadLimits, RasterSourceTurn, RasterSourcesParser, SharedRasterUri};
use semio_framework_value::{NativeDecodeControl, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, SharedUtf8, ValueError, retained_clone::retained_clone_grant_admits};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

/// 🖼️ Holds the paid parser allocation until its source, rows and backing are retired.
struct RosterSlot { parser: Option<RasterSourcesParser>, prepared: bool, lease: ControlledRetirement<SharedUtf8>, binding: Option<(u64, JsonReadLimits)> }
pub struct MountedRasterRoster { slot: Option<Box<RosterSlot>>, closing: bool }
impl Default for MountedRasterRoster {
    fn default() -> Self { Self { slot: None, closing: false } }
}
impl MountedRasterRoster {
    fn slot_bytes() -> usize { size_of::<RosterSlot>() }
    fn parser(&self) -> Option<&RasterSourcesParser> { self.slot.as_ref()?.parser.as_ref() }
    fn parser_mut(&mut self) -> Option<&mut RasterSourcesParser> { self.slot.as_mut()?.parser.as_mut() }
    /// 📏️ Quotes the next indivisible birth action.
    pub fn birth_demand(&self) -> RetirementDemand {
        if self.slot.is_none() { RetirementDemand { copy_bytes: size_of::<Option<Box<RosterSlot>>>() + Self::slot_bytes(), capacity_bytes: Self::slot_bytes(), depth: 1, ..Default::default() } }
        else if !self.slot.as_ref().unwrap().prepared { RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() } }
        else if self.slot.as_ref().unwrap().lease.original().is_none() { RetirementDemand { copy_bytes: size_of::<Option<SharedUtf8>>() + size_of::<Option<(u64, JsonReadLimits)>>(), depth: 1, ..Default::default() } }
        else { let mut demand = RasterSourcesParser::birth_demand(); demand.copy_bytes = demand.copy_bytes.saturating_add(size_of::<Option<SharedUtf8>>() + size_of::<Option<(u64, JsonReadLimits)>>()); demand }
    }
    /// 🌱️ Allocates and initializes one parser owner in independently funded turns.
    pub fn birth_step(&mut self, source: &SharedUtf8, generation: u64, limits: JsonReadLimits, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> {
        if self.closing || self.is_born() { return Err(invalid().into()); }
        let demand = self.birth_demand();
        let needed_items = 1;
        let needed_work = if self.slot.is_none() { 1 + Self::slot_bytes() as u64 } else { 1 };
        let denied = || RasterSourceTurn { step: RetainedCloneStep::Progress(Default::default()), needed_items, needed_copy: demand.copy_bytes, needed_depth: demand.depth, needed_work, needed_output: 0 };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < needed_work { return Ok(denied()); }
        if self.slot.is_none() {
            if effect.actual().is_some() { return Err(invalid().into()); }
            if !effect.performed(needed_work)? { return Ok(denied()); }
            *effect.actual() = Some(0);
            self.slot = Some(Box::new(RosterSlot { parser: None, prepared: false, lease: ControlledRetirement::empty(), binding: None })); *effect.actual() = Some(Self::slot_bytes());
            return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })));
        }
        let slot = self.slot.as_mut().unwrap();
        if !slot.prepared {
            if !effect.performed(1)? { return Ok(denied()); }
            slot.prepared = true;
            return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })));
        }
        if slot.lease.original().is_none() {
            if !source.has_owner() || source.len() < 2 || source.len() as u128 > u128::from(limits.maximum_bytes) || limits.maximum_depth < 2 { return Err(invalid().into()); }
            let (lease, mut progress) = source.admit_clone(effect).result?;
            *slot.lease.original_slot_mut().ok_or_else(invalid)? = Some(lease);
            slot.binding = Some((generation, limits));
            progress.copied_bytes = demand.copy_bytes;
            return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(progress)));
        }
        if slot.binding != Some((generation, limits)) || !slot.lease.original().is_some_and(|lease| lease.same_allocation(source)) { return Err(invalid().into()); }
        let mut grant = effect.grant();
        let binding_bytes = size_of::<Option<(u64, JsonReadLimits)>>();
        grant.maximum_copy_bytes -= binding_bytes;
        let step = RasterSourcesParser::birth_from_retained(source, generation, limits, slot.lease.original_slot_mut().ok_or_else(invalid)?, &mut slot.parser, &mut effect.nested(grant))?;
        match step {
            RetainedCloneStep::Complete(mut progress) => { slot.binding = None; progress.copied_bytes += binding_bytes; Ok(RasterSourceTurn::plain(RetainedCloneStep::Complete(progress))) },
            RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default() => Ok(denied()),
            step => Ok(RasterSourceTurn::plain(step)),
        }
    }
    /// 🪪️ Checks whether an unfinished birth still belongs to the same original source.
    pub fn accepts_birth(&self, source: &SharedUtf8, generation: u64, limits: JsonReadLimits) -> bool {
        !self.closing && self.slot.as_ref().is_none_or(|slot| match slot.lease.original() {
            Some(lease) => slot.binding == Some((generation, limits)) && lease.same_allocation(source),
            None => slot.binding.is_none(),
        })
    }
    pub fn is_born(&self) -> bool { self.parser().is_some() }
    /// ⛽️ Quotes the next parser or birth action before its continuation moves.
    pub fn next_work(&self, source: &SharedUtf8, generation: u64) -> Result<u64, ValueError> {
        match self.parser() { Some(parser) => parser.next_work_shared(source, generation), None if self.slot.is_none() => Ok(1 + Self::slot_bytes() as u64), None => Ok(1) }
    }
    pub fn last_failure_progress(&self) -> RetainedCloneProgress { self.parser().map_or_else(Default::default, RasterSourcesParser::last_failure_progress) }
    pub fn matches(&self, source: &SharedUtf8, generation: u64) -> bool { !self.closing && self.parser().is_some_and(|parser| parser.matches_shared(source, generation)) }
    pub fn complete(&self, source: &SharedUtf8, generation: u64) -> bool { !self.closing && self.parser().is_some_and(|parser| parser.complete_shared(source, generation)) }
    pub fn len(&self, source: &SharedUtf8, generation: u64) -> Option<usize> { if self.closing { None } else { self.parser()?.len_shared(source, generation) } }
    pub fn row_demand(&self, source: &SharedUtf8, generation: u64, index: usize) -> Result<(RetirementDemand, u64), ValueError> { if self.closing { return Err(invalid()); } self.parser().ok_or_else(invalid)?.row_demand_shared(source, generation, index) }
    pub fn row<'a>(&'a self, source: &'a SharedUtf8, generation: u64, index: usize) -> Option<(&'a str, SharedRasterUri<'a>)> { if self.closing { None } else { self.parser()?.row_shared(source, generation, index) } }
    pub fn step(&mut self, source: &SharedUtf8, generation: u64, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> { if self.closing { return Err(invalid().into()); } self.parser_mut().ok_or_else(invalid)?.step_shared(source, generation, control, effect) }
    pub fn cancel(&mut self) { self.closing = true; if let Some(parser) = self.parser_mut() { parser.cancel(); } }
    pub fn terminal_is_empty(&self) -> bool { self.slot.is_none() }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(invalid()); }
        if let Some(parser) = self.parser() { if !parser.terminal_is_empty() { return parser.close_demand(body); } }
        if let Some(slot) = self.slot.as_ref() { if !slot.lease.terminal_is_empty() { return slot.lease.selected_demand(body); } }
        Ok(RetirementDemand { copy_bytes: if self.slot.is_some() { size_of::<Option<Box<RosterSlot>>>() + size_of::<Option<(u64, JsonReadLimits)>>() + 2 * size_of::<bool>() } else { 0 }, release_bytes: if self.slot.is_some() { Self::slot_bytes() } else { 0 }, depth: 1, ..Default::default() })
    }
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(invalid()); }
        if let Some(parser) = self.parser() { if !parser.terminal_is_empty() { return parser.close_work_demand(body); } }
        if let Some(slot) = self.slot.as_ref() { if !slot.lease.terminal_is_empty() { return slot.lease.next_computational_work(body); } }
        Ok(u64::from(self.slot.is_some()))
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        if let Some(parser) = self.parser_mut() { if !parser.terminal_is_empty() { return parser.close_step(body, effect); } }
        if let Some(slot) = self.slot.as_mut() { if !slot.lease.terminal_is_empty() { return slot.lease.step(body, effect); } }
        if self.slot.is_none() { self.closing = false; return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 }); }
        let demand = match self.close_demand(body) { Ok(demand) => demand, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        if !retained_clone_grant_admits(effect.grant(), demand) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }); }
        match effect.performed(1) { Ok(true) => {}, Ok(false) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }), Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) }
        drop(self.slot.take()); self.closing = false;
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 })
    }
}

impl Drop for MountedRasterRoster {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mounted raster roster abandoned before terminal-empty"); }
}
