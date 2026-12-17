//! 🧱️ Funded custody for one mounted raster source parser.
use super::{invalid, JsonError, JsonReadLimits, RasterSourceTurn, RasterSourcesParser, SharedRasterUri};
use semio_framework_value::{NativeDecodeControl, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, SharedUtf8, ValueError, retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

/// 🖼️ Holds the paid parser allocation until its source, rows and backing are retired.
#[derive(Default)]
pub struct MountedRasterRoster { slot: Option<Box<Option<RasterSourcesParser>>>, prepared: bool, closing: bool }
impl MountedRasterRoster {
    fn slot_bytes() -> usize { size_of::<Option<RasterSourcesParser>>() }
    fn parser(&self) -> Option<&RasterSourcesParser> { self.slot.as_ref()?.as_ref().as_ref() }
    fn parser_mut(&mut self) -> Option<&mut RasterSourcesParser> { self.slot.as_mut()?.as_mut().as_mut() }
    /// 📏️ Quotes the next indivisible birth action.
    pub fn birth_demand(&self) -> RetirementDemand {
        if self.slot.is_none() { RetirementDemand { copy_bytes: size_of::<Option<Box<Option<RasterSourcesParser>>>>(), capacity_bytes: Self::slot_bytes(), depth: 1, ..Default::default() } }
        else if !self.prepared { RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() } }
        else { RasterSourcesParser::birth_demand() }
    }
    /// 🌱️ Allocates and initializes one parser owner in independently funded turns.
    pub fn birth_step(&mut self, source: &SharedUtf8, generation: u64, limits: JsonReadLimits, effect: &mut RetainedAllocationEffect<'_>) -> Result<RasterSourceTurn, JsonError> {
        if self.closing || self.is_born() { return Err(invalid().into()); }
        let demand = self.birth_demand();
        let parser_birth = self.slot.is_some() && self.prepared;
        let needed_items = if parser_birth { 2 } else { 1 };
        let needed_work = if parser_birth { 2 } else { 1 };
        let denied = || RasterSourceTurn { step: RetainedCloneStep::Progress(Default::default()), needed_items, needed_copy: demand.copy_bytes, needed_depth: demand.depth, needed_work, needed_output: 0 };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(denied()); }
        if self.slot.is_none() {
            if effect.actual().is_some() { return Err(invalid().into()); }
            if !effect.performed(1)? { return Ok(denied()); }
            self.slot = Some(Box::new(None)); *effect.actual() = Some(Self::slot_bytes());
            return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })));
        }
        if !self.prepared {
            if !effect.performed(1)? { return Ok(denied()); }
            self.prepared = true;
            return Ok(RasterSourceTurn::plain(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })));
        }
        let step = RasterSourcesParser::birth_shared(source, generation, limits, self.slot.as_mut().unwrap().as_mut(), effect)?;
        if matches!(step, RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()) { Ok(denied()) } else { Ok(RasterSourceTurn::plain(step)) }
    }
    pub fn is_born(&self) -> bool { self.parser().is_some() }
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
        Ok(RetirementDemand { release_bytes: if self.slot.is_some() { Self::slot_bytes() } else { 0 }, depth: 1, ..Default::default() })
    }
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(invalid()); }
        if let Some(parser) = self.parser() { if !parser.terminal_is_empty() { return parser.close_work_demand(body); } }
        Ok(u64::from(self.slot.is_some()))
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        if let Some(parser) = self.parser_mut() { if !parser.terminal_is_empty() { return parser.close_step(body, effect); } }
        if self.slot.is_none() { self.closing = false; self.prepared = false; return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 }); }
        let demand = match self.close_demand(body) { Ok(demand) => demand, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        if !retained_clone_grant_admits(effect.grant(), demand) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }); }
        match effect.performed(1) { Ok(true) => {}, Ok(false) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }), Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) }
        drop(self.slot.take()); self.prepared = false; self.closing = false;
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 })
    }
}

impl Drop for MountedRasterRoster {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mounted raster roster abandoned before terminal-empty"); }
}
