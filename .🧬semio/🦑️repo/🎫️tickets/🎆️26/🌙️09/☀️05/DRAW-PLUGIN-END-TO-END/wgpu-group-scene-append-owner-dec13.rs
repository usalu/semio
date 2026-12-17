//! 🔒 Own the unpublished frame throughout a retained Canvas append or rollback.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_ui_draw_contract::{DrawList, RetainedAppendStep, RetainedAppendToken, RetainedOutputError};

/// 🧭 The only states in which the private frame can be recovered are terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasAppendPhase { Ready, Appending, Cancelling, Committed, RolledBack, Rejected }

/// 📦 Owns both the unpublished destination and the candidate until transfer or rollback.
pub struct CanvasAppendOwner {
    target: Option<DrawList>,
    candidate: Option<DrawList>,
    token: Option<RetainedAppendToken>,
    phase: CanvasAppendPhase,
}

impl CanvasAppendOwner {
    /// 🏁 Starts with two private lists; no shared draw list is borrowed.
    pub fn new(target: DrawList, candidate: DrawList) -> Self {
        Self { target: Some(target), candidate: Some(candidate), token: None, phase: CanvasAppendPhase::Ready }
    }

    /// 🔎 Reports whether the owner can release its frame.
    pub fn phase(&self) -> CanvasAppendPhase { self.phase }

    /// 📏 Reports the next ownership demand before advancing.
    pub fn demand(&self) -> Result<Option<RetainedCloneGrant>, RetainedOutputError> {
        let target = self.target.as_ref().expect("owned target");
        match self.phase {
            CanvasAppendPhase::Ready => Ok(Some(DrawList::retained_append_begin_demand())),
            CanvasAppendPhase::Appending => target.next_retained_append_demand(self.token.expect("active token")).map(Some),
            CanvasAppendPhase::Cancelling => target.next_retained_append_cancel_demand(self.token.expect("active token")).map(Some),
            _ => Ok(None),
        }
    }

    /// ↩️ Requests bounded rollback without exposing a partially appended frame.
    pub fn cancel(&mut self) {
        match self.phase {
            CanvasAppendPhase::Ready => self.phase = CanvasAppendPhase::Rejected,
            CanvasAppendPhase::Appending => self.phase = CanvasAppendPhase::Cancelling,
            _ => {}
        }
    }

    /// 🧩 Advances one admitted append or rollback step and reports its ownership work.
    pub fn step(&mut self) -> (Result<(), RetainedOutputError>, RetainedCloneProgress) {
        let target = self.target.as_mut().expect("owned target");
        match self.phase {
            CanvasAppendPhase::Ready => {
                let (result, progress) = target.begin_retained_append(self.candidate.as_mut().expect("owned candidate"));
                match result {
                    Ok(token) => { self.token = Some(token); self.phase = CanvasAppendPhase::Appending; (Ok(()), progress) }
                    Err(error) => { self.phase = CanvasAppendPhase::Rejected; (Err(error), progress) }
                }
            }
            CanvasAppendPhase::Appending => {
                let (result, progress) = target.step_retained_append(self.token.expect("active token"));
                match result {
                    Ok(RetainedAppendStep::Pending) => (Ok(()), progress),
                    Ok(RetainedAppendStep::Complete) => { self.phase = CanvasAppendPhase::Committed; (Ok(()), progress) }
                    Err(error) => { self.phase = CanvasAppendPhase::Cancelling; (Err(error), progress) }
                }
            }
            CanvasAppendPhase::Cancelling => {
                let (result, progress) = target.cancel_retained_append_step(self.token.expect("active token"));
                match result {
                    Ok(RetainedAppendStep::Pending) => (Ok(()), progress),
                    Ok(RetainedAppendStep::Complete) => { self.phase = CanvasAppendPhase::RolledBack; (Ok(()), progress) }
                    Err(error) => (Err(error), progress),
                }
            }
            _ => (Ok(()), RetainedCloneProgress::default()),
        }
    }

    /// 🔓 Releases a terminal frame and the residual candidate, never an in-flight frame.
    pub fn into_terminal(mut self) -> Result<(DrawList, DrawList, CanvasAppendPhase), Self> {
        match self.phase {
            CanvasAppendPhase::Committed | CanvasAppendPhase::RolledBack | CanvasAppendPhase::Rejected => {
                Ok((self.target.take().expect("owned target"), self.candidate.take().expect("owned candidate"), self.phase))
            }
            _ => Err(self),
        }
    }
}
