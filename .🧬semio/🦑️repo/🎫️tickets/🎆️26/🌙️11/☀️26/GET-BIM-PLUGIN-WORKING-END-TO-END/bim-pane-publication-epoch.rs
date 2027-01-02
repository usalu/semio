use std::num::NonZeroU64;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum PaneEpoch {
    #[default]
    Untracked,
    Mounted(NonZeroU64),
    Retired(NonZeroU64),
}

impl PaneEpoch {
    /// 🌱️ Admits a new mount only beyond the most recently retired epoch.
    pub(super) fn mount(&mut self, epoch: NonZeroU64) -> bool {
        match *self {
            Self::Mounted(current) => return current == epoch,
            Self::Retired(previous) if epoch <= previous => return false,
            _ => {}
        }
        *self = Self::Mounted(epoch);
        true
    }

    /// 🛑️ Revokes exactly the named mount without disturbing a later epoch.
    pub(super) fn retire(&mut self, epoch: NonZeroU64) -> bool {
        match *self {
            Self::Mounted(current) if current == epoch => {
                *self = Self::Retired(epoch);
                true
            }
            Self::Retired(current) => current == epoch,
            _ => false,
        }
    }

    /// 📸️ Captures the epoch held by this pane's current publication authority.
    pub(super) fn captured(self) -> Option<NonZeroU64> {
        match self {
            Self::Mounted(epoch) => Some(epoch),
            _ => None,
        }
    }

    /// 🧱️ Fences each publication step against the pane's current epoch.
    pub(super) fn admits(self, capture: Option<NonZeroU64>) -> bool {
        match self {
            Self::Untracked => capture.is_none(),
            Self::Mounted(epoch) => capture == Some(epoch),
            Self::Retired(_) => false,
        }
    }
}
