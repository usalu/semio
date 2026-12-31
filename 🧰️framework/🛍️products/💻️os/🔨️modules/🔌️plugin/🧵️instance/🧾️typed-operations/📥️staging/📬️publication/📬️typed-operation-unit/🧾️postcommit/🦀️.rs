//! 🧾️ Checks whether a committed artifact still owns its publication frontier.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Frontier {
    pub generation: u64,
    pub revision: [u8; 32],
    pub incarnation: u64,
}

pub(super) fn stale(committed: Frontier, current: Frontier, cancelled: bool) -> bool {
    cancelled || committed != current
}

#[cfg(test)]
#[path = "../🧪️tests/🧾️postcommit.rs"]
mod tests;
