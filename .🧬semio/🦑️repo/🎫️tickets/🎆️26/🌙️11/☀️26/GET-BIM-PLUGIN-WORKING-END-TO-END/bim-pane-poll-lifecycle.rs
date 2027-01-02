/// 🪪️ Exact instance lifetime carried by a dedicated platform poll fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanePollLifetime {
    pub activation_generation: u64,
    pub instance_id: u32,
    pub guest_lifetime: u64,
}

/// 🚦️ A committed mount or a fully retired pane; this excludes pre-close gesture retirement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollKind { CommittedMount, Retired }

/// 📬️ An untrusted decoded lifecycle fact, not itself proof of Worker authority.
pub struct PanePollInput<'a> {
    pub lifetime: PanePollLifetime,
    pub transition_sequence: u64,
    pub pane_epoch: u64,
    pub window_id: &'a str,
    pub window_kind_id: &'a str,
    pub kind: PanePollKind,
}

impl PanePollInput<'_> {
    /// 🛡️ Requires the owning instance lifetime and exact roster target before a fact can be considered.
    pub fn matches_scope(&self, expected: PanePollLifetime, window_id: &str, window_kind_id: &str) -> bool {
        self.lifetime == expected && self.transition_sequence != 0 && self.pane_epoch != 0
            && !self.window_id.is_empty() && self.window_id.len() <= 256
            && !self.window_kind_id.is_empty() && self.window_kind_id.len() <= 256
            && self.window_id == window_id && self.window_kind_id == window_kind_id
    }
}
