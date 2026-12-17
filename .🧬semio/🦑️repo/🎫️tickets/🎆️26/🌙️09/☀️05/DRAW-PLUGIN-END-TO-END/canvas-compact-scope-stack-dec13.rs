//! 🪜 Fixed-depth Canvas scope stack matching compact begin and end operations.

use crate::indexed_scope_planner::CanvasCompactScopeOp;
use semio_ui_draw_contract::GroupMark;

/// 📦 Keeps at most four group marks inline, without allocating per frame.
pub struct CanvasCompactScopeStack { entries: [Option<(CanvasCompactScopeOp, GroupMark)>; 4], len: usize }

impl Default for CanvasCompactScopeStack {
    fn default() -> Self { Self { entries: [None; 4], len: 0 } }
}

impl CanvasCompactScopeStack {
    /// 🏁 Reports a balanced scope stack.
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// 📏 Reports whether one more nesting level fits.
    pub fn can_begin(&self) -> bool { self.len < self.entries.len() }
    /// ♻️ Clears inline marks when the enclosing private draw is being retired.
    pub fn clear(&mut self) { self.entries = [None; 4]; self.len = 0; }
    /// 📥 Remembers one exact group or isolated-node opening.
    pub fn begin(&mut self, op: CanvasCompactScopeOp, mark: GroupMark) -> bool {
        if self.len == self.entries.len() || !matches!(op, CanvasCompactScopeOp::BeginGroup(_) | CanvasCompactScopeOp::BeginLayer(_)) { return false; }
        self.entries[self.len] = Some((op, mark)); self.len += 1; true
    }
    /// 📤 Removes only the matching innermost scope.
    pub fn end(&mut self, op: CanvasCompactScopeOp) -> Option<GroupMark> {
        let index = self.len.checked_sub(1)?;
        let (open, mark) = self.entries[index]?;
        let matches = match (open, op) {
            (CanvasCompactScopeOp::BeginGroup(a), CanvasCompactScopeOp::EndGroup(b)) => a == b,
            (CanvasCompactScopeOp::BeginLayer(a), CanvasCompactScopeOp::EndLayer(b)) => a == b,
            _ => false,
        };
        if !matches { return None; }
        self.entries[index] = None; self.len = index; Some(mark)
    }
    /// 🫥 Reports whether this paint is inside its own isolated node scope.
    pub fn isolates(&self, index: usize) -> bool {
        self.len.checked_sub(1).and_then(|at| self.entries[at]).is_some_and(|(op, _)| op == CanvasCompactScopeOp::BeginLayer(index))
    }
}
