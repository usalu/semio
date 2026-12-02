//! 🎮️ Borrowed create semantics validate one native field before bounded duplicate lookup.

use crate::standards::v1::subsets::any::schema::mutations::create_node::CreateNode;
use crate::{Puzzle2dSnapshot, standards::v1::subsets::any::schema::lookup::{Puzzle2dLookupStep, pay}};
use crate::standards::v1::subsets::any::schema::lookup::borrowed::{BorrowedIdentity,BorrowedNodeLookup};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle2dCreateNodeDisposition { Changed, DuplicateId, NonfiniteX, NonfiniteY, InvalidShape, InvalidRadius, InvalidWidth, InvalidHeight, InvalidScale, InvalidHandleAngle, InvalidHandleRadius, InvalidHandleScale }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Puzzle2dCreateNodePlan {
    pub disposition: Puzzle2dCreateNodeDisposition,
    pub position: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle2dCreateNodePreparationStep { Pending(RetainedCloneProgress), Complete { plan: Puzzle2dCreateNodePlan, progress: RetainedCloneProgress } }

pub struct Puzzle2dCreateNodePreparationCursor {
    source: BorrowedIdentity,
    mutation: BorrowedIdentity,
    lookup: BorrowedNodeLookup,
    phase: u8,
    handle: usize,
    handle_field: u8,
    disposition: Puzzle2dCreateNodeDisposition,
    output: Option<Puzzle2dCreateNodePlan>,
    spent: bool,
    closing: bool,
}

impl Default for Puzzle2dCreateNodePreparationCursor {
    fn default() -> Self { Self { source: Default::default(), mutation: Default::default(), lookup: BorrowedNodeLookup::default(), phase: 0, handle: 0, handle_field: 0, disposition: Puzzle2dCreateNodeDisposition::Changed, output: None, spent: false, closing: false } }
}

impl Puzzle2dCreateNodePreparationCursor {
    pub fn advance_demand(&self, source: RetainedCloneRef<'_, Puzzle2dSnapshot>, mutation: RetainedCloneRef<'_, CreateNode>) -> Result<(RetirementDemand,u64), ValueError> {
        if self.closing || self.spent { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "create preparation is closing or spent")); }
        let source_bound=self.source.check(source)?;
        let mutation_bound=self.mutation.check(mutation)?;
        if !source_bound { return Ok((self.source.bind_demand(),1)); }
        if !mutation_bound { return Ok((self.mutation.bind_demand(),1)); }
        if self.output.is_some() { return Ok((RetirementDemand::default(),0)); }
        let node=&mutation.get().node;
        let bytes=if self.phase<7 || self.phase==7 && self.handle<node.handles.len() {
            match self.phase { 0|1=>size_of::<f64>(), 2=>node.shape.as_ref().map_or(0,|shape|if shape.len()==6 || shape.len()==9 {shape.len()} else {0}), 7 if self.handle_field==0=>size_of::<f64>(), _=>size_of::<Option<f64>>() }
        } else if self.phase==7 { 0 }
        else if self.phase==8 { return self.lookup.advance_demand(source.get(),&node.id); }
        else { size_of::<Option<usize>>()+size_of::<usize>() };
        Ok((RetirementDemand {copy_bytes:bytes,depth:1,..Default::default()},1))
    }

    pub fn advance(&mut self, source: RetainedCloneRef<'_, Puzzle2dSnapshot>, mutation: RetainedCloneRef<'_, CreateNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Puzzle2dCreateNodePreparationStep, ValueError> {
        let grant = effect.grant();
        if self.closing || self.spent { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "create preparation is closing or spent")); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(Puzzle2dCreateNodePreparationStep::Pending(Default::default())); }
        if let Some(progress)=self.source.bind(source,effect)?{return Ok(Puzzle2dCreateNodePreparationStep::Pending(progress))}
        if let Some(progress)=self.mutation.bind(mutation,effect)?{return Ok(Puzzle2dCreateNodePreparationStep::Pending(progress))}
        if let Some(plan) = self.output { return Ok(Puzzle2dCreateNodePreparationStep::Complete { plan, progress: Default::default() }); }
        let (quote, _)=self.advance_demand(source,mutation)?;
        let node = &mutation.get().node;
        if self.phase < 7 || self.phase == 7 && self.handle < node.handles.len() {
            let bytes = quote.copy_bytes;
            if grant.maximum_copy_bytes < bytes || !pay(effect)? { return Ok(Puzzle2dCreateNodePreparationStep::Pending(Default::default())); }
            let invalid = match self.phase {
                0 => (!node.x.is_finite()).then_some(Puzzle2dCreateNodeDisposition::NonfiniteX),
                1 => (!node.y.is_finite()).then_some(Puzzle2dCreateNodeDisposition::NonfiniteY),
                2 => node.shape.as_ref().filter(|shape| !(shape.eq_str("circle") || shape.eq_str("rectangle"))).map(|_| Puzzle2dCreateNodeDisposition::InvalidShape),
                3 => node.radius.filter(|value| !value.is_finite() || *value <= 0.0).map(|_| Puzzle2dCreateNodeDisposition::InvalidRadius),
                4 => node.width.filter(|value| !value.is_finite() || *value <= 0.0).map(|_| Puzzle2dCreateNodeDisposition::InvalidWidth),
                5 => node.height.filter(|value| !value.is_finite() || *value <= 0.0).map(|_| Puzzle2dCreateNodeDisposition::InvalidHeight),
                6 => node.scale.filter(|value| !value.is_finite() || *value <= 0.0).map(|_| Puzzle2dCreateNodeDisposition::InvalidScale),
                _ => { let handle = node.handles.get(self.handle).expect("immutable create preparation handle"); match self.handle_field { 0 => (!handle.angle.is_finite()).then_some(Puzzle2dCreateNodeDisposition::InvalidHandleAngle), 1 => handle.radius.filter(|value| !value.is_finite() || *value <= 0.0).map(|_| Puzzle2dCreateNodeDisposition::InvalidHandleRadius), _ => handle.scale.filter(|value| !value.is_finite() || *value <= 0.0).map(|_| Puzzle2dCreateNodeDisposition::InvalidHandleScale) } },
            };
            if let Some(invalid) = invalid { self.disposition = invalid; self.phase = 9; }
            else if self.phase < 7 { self.phase += 1; }
            else if self.handle_field < 2 { self.handle_field += 1; }
            else { self.handle += 1; self.handle_field = 0; }
            return Ok(Puzzle2dCreateNodePreparationStep::Pending(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
        }
        if self.phase == 7 { if !pay(effect)? { return Ok(Puzzle2dCreateNodePreparationStep::Pending(Default::default())); } self.phase = 8; return Ok(Puzzle2dCreateNodePreparationStep::Pending(RetainedCloneProgress { copied_items: 1, ..Default::default() })); }
        if self.phase == 8 {
            return match self.lookup.advance(source, mutation.project(1, |payload| &payload.node).project(1, |node| &node.id), effect)? {
                Puzzle2dLookupStep::Pending(progress) => Ok(Puzzle2dCreateNodePreparationStep::Pending(progress)),
                Puzzle2dLookupStep::Complete { location, progress } => { if location.is_some() { self.disposition = Puzzle2dCreateNodeDisposition::DuplicateId; } self.lookup.take(); self.phase = 9; Ok(Puzzle2dCreateNodePreparationStep::Pending(progress)) },
            };
        }
        let bytes = quote.copy_bytes;
        if grant.maximum_copy_bytes < bytes || !pay(effect)? { return Ok(Puzzle2dCreateNodePreparationStep::Pending(Default::default())); }
        let position = (self.disposition == Puzzle2dCreateNodeDisposition::Changed).then(|| mutation.get().index.unwrap_or(source.get().nodes.len()).min(source.get().nodes.len()));
        let plan = Puzzle2dCreateNodePlan { disposition: self.disposition, position };
        self.output = Some(plan);
        Ok(Puzzle2dCreateNodePreparationStep::Complete { plan, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } })
    }

    pub fn take(&mut self) -> Option<Puzzle2dCreateNodePlan> { if self.closing { return None; } let output = self.output.take(); if output.is_some() { self.spent = true; } output }

    pub fn begin_close(&mut self) { self.closing = true; self.lookup.begin_close(); }

    pub fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { if self.output.is_some(){return Ok(size_of_val(&self.output));}if !self.lookup.terminal_is_empty(){return self.lookup.next_close_copy_byte_demand();}Ok((if self.source.is_empty(){&self.mutation}else{&self.source}).close_demand().copy_bytes) }
    pub fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { if self.output.is_some(){return Ok(0);}if !self.lookup.terminal_is_empty(){return self.lookup.next_close_capacity_byte_demand(body);}Ok(0) }
    pub fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { if self.output.is_some(){return Ok(0);}if !self.lookup.terminal_is_empty(){return self.lookup.next_close_release_byte_demand();}Ok(0) }
    pub fn next_close_depth_demand(&self) -> Result<usize, ValueError> { if self.output.is_some(){return Ok(1);}if !self.lookup.terminal_is_empty(){return self.lookup.next_close_depth_demand();}Ok((if self.source.is_empty(){&self.mutation}else{&self.source}).close_demand().depth) }
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { let result = self.close_stepped(effect); RetirementPollExit::settle(effect, result) }

    fn close_stepped(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        let grant = effect.grant();
        if !self.closing { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "create preparation closure was not started").into()); }
        if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()));}if grant.maximum_items==0||grant.maximum_depth==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
        if self.output.is_some(){let bytes=size_of_val(&self.output);if grant.maximum_copy_bytes<bytes||!pay(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()));}self.output=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));}
        if !self.lookup.terminal_is_empty(){return Ok(RetainedCloneStep::Progress(RetirementPollExit::resume(self.lookup.close_step(effect))?.progress()));}
        let progress=(if self.source.is_empty(){&mut self.mutation}else{&mut self.source}).close(effect)?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
    }

    pub fn terminal_is_empty(&self) -> bool { self.closing && self.output.is_none() && self.lookup.terminal_is_empty() && self.source.is_empty() && self.mutation.is_empty() }
}





#[path = "📸️candidate/🦀️.rs"]
pub mod candidate;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
