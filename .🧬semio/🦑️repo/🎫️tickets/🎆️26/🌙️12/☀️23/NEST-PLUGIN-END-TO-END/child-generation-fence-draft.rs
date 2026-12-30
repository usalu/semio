//! 🪆️ Child-generation observation for explicitly child-dependent tool runs.

/// 🔖️ The child generation captured with the immutable view, or no child dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRunChildGeneration {
    Independent,
    Captured(u64),
}

/// 🚦️ What the host may do at a tick or publication boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRunChildGenerationAction {
    Continue,
    RejectStale,
    FinishCommitted,
}

impl ToolRunChildGeneration {
    /// 👀️ Rejects a changed child root before commit and leaves a committed publication to finish.
    pub fn observe(self, current: u64, committed: bool) -> ToolRunChildGenerationAction {
        match self {
            Self::Independent => ToolRunChildGenerationAction::Continue,
            Self::Captured(generation) if generation == current => ToolRunChildGenerationAction::Continue,
            Self::Captured(_) if committed => ToolRunChildGenerationAction::FinishCommitted,
            Self::Captured(_) => ToolRunChildGenerationAction::RejectStale,
        }
    }
}
