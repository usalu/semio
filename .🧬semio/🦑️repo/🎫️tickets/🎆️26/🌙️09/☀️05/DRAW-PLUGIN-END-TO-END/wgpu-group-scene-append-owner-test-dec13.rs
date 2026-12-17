//! 🧪 Exercise private ownership and every append cancellation boundary.

extern crate self as semio_framework_job;
extern crate self as semio_ui_draw_contract;

#[derive(Default)] pub struct RetainedCloneGrant;
#[derive(Default)] pub struct RetainedCloneProgress;
#[derive(Clone, Copy)] pub struct RetainedAppendToken;
#[derive(Debug)] pub struct RetainedOutputError;
pub enum RetainedAppendStep { Pending, Complete }
#[derive(Default)] pub struct DrawList { values: Vec<u8>, source: Vec<u8>, base: usize, reject: bool, fail: bool }

impl DrawList {
    pub fn retained_append_begin_demand() -> RetainedCloneGrant { RetainedCloneGrant }
    pub fn next_retained_append_demand(&self, _: RetainedAppendToken) -> Result<RetainedCloneGrant, RetainedOutputError> { Ok(RetainedCloneGrant) }
    pub fn next_retained_append_cancel_demand(&self, _: RetainedAppendToken) -> Result<RetainedCloneGrant, RetainedOutputError> { Ok(RetainedCloneGrant) }
    pub fn begin_retained_append(&mut self, candidate: &mut Self) -> (Result<RetainedAppendToken, RetainedOutputError>, RetainedCloneProgress) {
        if self.reject { return (Err(RetainedOutputError), RetainedCloneProgress); }
        self.base = self.values.len(); self.source = std::mem::take(&mut candidate.values);
        (Ok(RetainedAppendToken), RetainedCloneProgress)
    }
    pub fn step_retained_append(&mut self, _: RetainedAppendToken) -> (Result<RetainedAppendStep, RetainedOutputError>, RetainedCloneProgress) {
        if self.fail { self.fail = false; return (Err(RetainedOutputError), RetainedCloneProgress); }
        if self.source.is_empty() { return (Ok(RetainedAppendStep::Complete), RetainedCloneProgress); }
        self.values.push(self.source.remove(0)); (Ok(RetainedAppendStep::Pending), RetainedCloneProgress)
    }
    pub fn cancel_retained_append_step(&mut self, _: RetainedAppendToken) -> (Result<RetainedAppendStep, RetainedOutputError>, RetainedCloneProgress) {
        if self.values.len() > self.base { self.values.pop(); return (Ok(RetainedAppendStep::Pending), RetainedCloneProgress); }
        if !self.source.is_empty() { self.source.pop(); return (Ok(RetainedAppendStep::Pending), RetainedCloneProgress); }
        (Ok(RetainedAppendStep::Complete), RetainedCloneProgress)
    }
}

#[path = "wgpu-group-scene-append-owner-dec13.rs"] mod owner;
use owner::{CanvasAppendOwner, CanvasAppendPhase};

fn lists() -> (DrawList, DrawList) { (DrawList { values: vec![1], ..Default::default() }, DrawList { values: vec![2, 3, 4], ..Default::default() }) }
fn rollback(mut owner: CanvasAppendOwner) -> DrawList {
    owner.cancel();
    while owner.phase() == CanvasAppendPhase::Cancelling { assert!(owner.demand().unwrap().is_some()); owner.step().0.unwrap(); }
    let (target, _, phase) = owner.into_terminal().ok().unwrap();
    assert_eq!(phase, CanvasAppendPhase::RolledBack); target
}

#[test] fn append_and_each_rollback_boundary() {
    for boundary in 0..=4 {
        let (target, candidate) = lists(); let mut owner = CanvasAppendOwner::new(target, candidate);
        assert!(owner.demand().unwrap().is_some()); owner.step().0.unwrap();
        for _ in 0..boundary { owner.step().0.unwrap(); }
        if boundary == 4 {
            let (target, candidate, phase) = owner.into_terminal().ok().unwrap();
            assert_eq!(phase, CanvasAppendPhase::Committed); assert_eq!(target.values, [1, 2, 3, 4]); assert!(candidate.values.is_empty());
        } else {
            let owner = owner.into_terminal().err().unwrap();
            let target = rollback(owner); assert_eq!(target.values, [1]);
        }
    }
}

#[test] fn rejected_and_failed_transfers_keep_ownership() {
    let (mut target, candidate) = lists(); target.reject = true;
    let mut owner = CanvasAppendOwner::new(target, candidate); assert!(owner.step().0.is_err());
    let (target, candidate, phase) = owner.into_terminal().ok().unwrap();
    assert_eq!(phase, CanvasAppendPhase::Rejected); assert_eq!(target.values, [1]); assert_eq!(candidate.values, [2, 3, 4]);
    let (mut target, candidate) = lists(); target.fail = true;
    let mut owner = CanvasAppendOwner::new(target, candidate); owner.step().0.unwrap(); assert!(owner.step().0.is_err());
    assert_eq!(owner.phase(), CanvasAppendPhase::Cancelling); assert_eq!(rollback(owner).values, [1]);
}
