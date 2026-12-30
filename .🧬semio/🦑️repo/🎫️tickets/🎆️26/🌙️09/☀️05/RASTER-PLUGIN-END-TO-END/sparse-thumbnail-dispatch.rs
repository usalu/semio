//! 🧭️ Fixed-slot draft for a surface-scoped deferred thumbnail operation.
/// 🚦️ Dispatch and closure outcomes for one source-bound operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Refused, Started, Closing, Waiting, Refresh, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Dispatched, Running, Closing }
#[derive(Clone, Copy, Debug)]
struct Active<S> { scope: S, ticket: u64, phase: Phase, valid: bool, complete: bool }

/// 🗂️ The caller must supply an exact immutable scope and keep this gate in the instance owner.
pub struct SparseDispatch<S> { current: Option<S>, pending: Option<S>, active: Option<Active<S>>, next: u64 }
impl<S: Copy + Eq> Default for SparseDispatch<S> {
    fn default() -> Self { Self { current: None, pending: None, active: None, next: 1 } }
}
impl<S: Copy + Eq> SparseDispatch<S> {
    /// 👁️ Records the newest demand without retaining any image data.
    pub fn visit(&mut self, scope: S) {
        self.current = Some(scope);
        if let Some(active) = self.active.as_mut() { if active.scope != scope { active.valid = false; active.phase = Phase::Closing } }
        if self.active.is_none_or(|active| active.scope != scope || !active.valid) { self.pending = Some(scope) }
    }
    /// 📨️ Issues one non-reusable ticket only when the previous slot is retired.
    pub fn effect(&mut self, scope: S) -> Option<u64> {
        if self.active.is_some() || self.current != Some(scope) || self.pending != Some(scope) { return None }
        let next = self.next.checked_add(1)?; let ticket = self.next; self.next = next;
        self.active = Some(Active { scope, ticket, phase: Phase::Dispatched, valid: true, complete: false }); self.pending = None; Some(ticket)
    }
    /// 🎟️ Rejects delayed effects after their scope or ticket changes.
    pub fn admit(&mut self, ticket: u64, scope: S) -> Outcome {
        let Some(active) = self.active.as_mut() else { return Outcome::Refused };
        if active.ticket != ticket || active.scope != scope || self.current != Some(scope) || active.phase != Phase::Dispatched { return Outcome::Refused }
        active.phase = Phase::Running; Outcome::Started
    }
    /// ✅️ Records completion provisionally; owners still require paid retirement.
    pub fn complete(&mut self, ticket: u64, scope: S) -> Outcome {
        let Some(active) = self.active.as_mut() else { return Outcome::Refused };
        if active.ticket != ticket || active.scope != scope || self.current != Some(scope) || active.phase != Phase::Running { return Outcome::Refused }
        active.complete = true; active.phase = Phase::Closing; Outcome::Closing
    }
    /// 🛑️ Invalidates a running or provisionally complete operation.
    pub fn cancel(&mut self, ticket: u64) -> Outcome {
        let Some(active) = self.active.as_mut().filter(|active| active.ticket == ticket) else { return Outcome::Refused };
        active.valid = false; active.phase = Phase::Closing; Outcome::Closing
    }
    /// ♻️ Returns a refresh only after the actual retained owner confirms paid closure.
    pub fn retired(&mut self, ticket: u64, scope: S, paid: bool) -> Outcome {
        let Some(active) = self.active.filter(|active| active.ticket == ticket && active.scope == scope && active.phase == Phase::Closing) else { return Outcome::None };
        if !paid { return Outcome::Waiting }
        let refresh = active.valid && active.complete && self.current == Some(scope); self.active = None;
        if refresh { Outcome::Refresh } else { Outcome::None }
    }
}
